use std::fs::{File, OpenOptions};
#[cfg(not(unix))]
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
#[cfg(not(unix))]
use std::sync::Mutex;

use super::schema_cache::{recycle_slab_buf, take_slab_buf};

pub const SLAB_TARGET_BYTES: usize = 16 * 1024;
pub const DISK_STD_SLOT_BYTES: usize = 24 * 1024;
const DEFAULT_RAM_BUDGET_MB: usize = 384;

static SPILL_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
pub struct RamSlabBudget {
    limit_slabs: usize,
    live_slabs: AtomicUsize,
}

impl Default for RamSlabBudget {
    fn default() -> Self {
        Self::from_env()
    }
}

impl RamSlabBudget {
    pub fn new(limit_slabs: usize) -> Arc<RamSlabBudget> {
        Arc::new(RamSlabBudget {
            limit_slabs: limit_slabs.max(1),
            live_slabs: AtomicUsize::new(0),
        })
    }

    pub fn from_env() -> Self {
        let mb = std::env::var("TLARS_QUEUE_RAM_MB")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(DEFAULT_RAM_BUDGET_MB)
            .max(4);
        let slabs = (mb * 1024 * 1024) / SLAB_TARGET_BYTES;
        RamSlabBudget {
            limit_slabs: slabs.max(8),
            live_slabs: AtomicUsize::new(0),
        }
    }

    pub fn shared_from_env() -> Arc<RamSlabBudget> {
        Arc::new(Self::from_env())
    }

    #[inline]
    pub fn limit_slabs(&self) -> usize {
        self.limit_slabs
    }

    #[inline]
    pub(super) fn try_acquire(&self) -> bool {
        let mut cur = self.live_slabs.load(Ordering::Relaxed);
        loop {
            if cur >= self.limit_slabs {
                return false;
            }
            match self.live_slabs.compare_exchange_weak(
                cur,
                cur + 1,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => return true,
                Err(actual) => cur = actual,
            }
        }
    }

    #[inline]
    pub(super) fn force_acquire(&self) {
        self.live_slabs.fetch_add(1, Ordering::Relaxed);
    }

    #[inline]
    pub(super) fn release(&self, count: usize) {
        if count > 0 {
            self.live_slabs.fetch_sub(count, Ordering::Relaxed);
        }
    }

    pub fn live_slabs(&self) -> usize {
        self.live_slabs.load(Ordering::Relaxed)
    }
}

pub struct EncodedSlab {
    pub bytes: Vec<u8>,
    pub count: usize,
    pub level: u32,
}

impl Drop for EncodedSlab {
    fn drop(&mut self) {
        let buf = std::mem::take(&mut self.bytes);
        recycle_slab_buf(buf);
    }
}

impl std::fmt::Debug for EncodedSlab {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EncodedSlab")
            .field("byte_len", &self.bytes.len())
            .field("count", &self.count)
            .field("level", &self.level)
            .finish()
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct DiskSlabMeta {
    pub offset: u64,
    pub byte_len: u32,
    pub count: usize,
    pub level: u32,
    pub std_slot: bool,
}

pub(super) struct SpillFile {
    #[cfg(unix)]
    file: File,
    #[cfg(not(unix))]
    file: Mutex<File>,
    path: PathBuf,
    eof: u64,
    free_std_slots: Vec<u64>,
}

impl std::fmt::Debug for SpillFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SpillFile")
            .field("eof", &self.eof)
            .field("free_slots", &self.free_std_slots.len())
            .finish()
    }
}

impl Drop for SpillFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

#[cfg(unix)]
fn pwrite_all(file: &File, mut offset: u64, mut buf: &[u8]) -> std::io::Result<()> {
    use std::os::unix::fs::FileExt;
    while !buf.is_empty() {
        let written = file.write_at(buf, offset)?;
        if written == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::WriteZero,
                "short pwrite on slab spill",
            ));
        }
        offset += written as u64;
        buf = &buf[written..];
    }
    Ok(())
}

#[cfg(unix)]
fn pread_all(file: &File, mut offset: u64, mut buf: &mut [u8]) -> std::io::Result<()> {
    use std::os::unix::fs::FileExt;
    while !buf.is_empty() {
        let n = file.read_at(buf, offset)?;
        if n == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "short pread on slab spill",
            ));
        }
        offset += n as u64;
        buf = &mut buf[n..];
    }
    Ok(())
}

impl SpillFile {
    pub(super) fn create() -> SpillFile {
        let pid = std::process::id();
        let candidates = [std::env::temp_dir(), PathBuf::from("/tmp")];
        for dir in &candidates {
            for _ in 0..64 {
                let seq = SPILL_SEQ.fetch_add(1, Ordering::Relaxed);
                let path = dir.join(format!("tlcrs-qslab-{pid}-{seq}.bin"));
                if let Ok(file) = OpenOptions::new()
                    .read(true)
                    .write(true)
                    .create_new(true)
                    .open(&path)
                {
                    #[cfg(unix)]
                    {
                        let _ = std::fs::remove_file(&path);
                    }
                    return SpillFile {
                        #[cfg(unix)]
                        file,
                        #[cfg(not(unix))]
                        file: Mutex::new(file),
                        path,
                        eof: 0,
                        free_std_slots: Vec::new(),
                    };
                }
            }
        }
        panic!("could not create temporary frontier spill file");
    }

    pub(super) fn write_slab(&mut self, slab: EncodedSlab) -> DiskSlabMeta {
        let byte_len = slab.bytes.len();
        assert!(byte_len <= u32::MAX as usize, "slab size overflow");
        let (offset, std_slot) = if byte_len <= DISK_STD_SLOT_BYTES {
            if let Some(reused) = self.free_std_slots.pop() {
                (reused, true)
            } else {
                let off = self.eof;
                self.eof += DISK_STD_SLOT_BYTES as u64;
                (off, true)
            }
        } else {
            let off = self.eof;
            self.eof += byte_len as u64;
            (off, false)
        };
        #[cfg(unix)]
        {
            pwrite_all(&self.file, offset, &slab.bytes)
                .expect("failed writing frontier slab to disk");
        }
        #[cfg(not(unix))]
        {
            let mut f = self.file.lock().unwrap_or_else(|e| e.into_inner());
            f.seek(SeekFrom::Start(offset))
                .and_then(|_| f.write_all(&slab.bytes))
                .expect("failed writing frontier slab to disk");
        }
        DiskSlabMeta {
            offset,
            byte_len: byte_len as u32,
            count: slab.count,
            level: slab.level,
            std_slot,
        }
    }

    pub(super) fn read_slab(&mut self, meta: DiskSlabMeta, recycle: bool) -> EncodedSlab {
        let slab = self.peek_slab(meta);
        if recycle && meta.std_slot {
            self.free_std_slots.push(meta.offset);
        }
        slab
    }

    pub(super) fn peek_slab(&self, meta: DiskSlabMeta) -> EncodedSlab {
        let len = meta.byte_len as usize;
        let mut bytes = take_slab_buf(len);
        bytes.resize(len, 0);
        #[cfg(unix)]
        {
            pread_all(&self.file, meta.offset, &mut bytes)
                .expect("failed reading frontier slab from disk");
        }
        #[cfg(not(unix))]
        {
            let mut f = self.file.lock().unwrap_or_else(|e| e.into_inner());
            f.seek(SeekFrom::Start(meta.offset))
                .and_then(|_| f.read_exact(&mut bytes))
                .expect("failed reading frontier slab from disk");
        }
        EncodedSlab {
            bytes,
            count: meta.count,
            level: meta.level,
        }
    }
}
