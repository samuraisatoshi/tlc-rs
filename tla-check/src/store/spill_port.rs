// obsidian-vault/01-Architecture/FRONTIER-STORE.md
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use super::schema_cache::recycle_slab_buf;

pub const SLAB_TARGET_BYTES: usize = 32 * 1024;
pub const SLAB_MAX_COUNT: usize = 512;
const DEFAULT_RAM_BUDGET_MB: usize = 384;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiskSlabHandle {
    pub segment_id: u64,
    pub offset: u64,
    pub disk_len: u32,
    pub raw_len: u32,
    pub count: usize,
    pub level: u32,
    pub compressed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpillError {
    DiskLimitExceeded,
}

pub trait BlockCompressor: Send + Sync {
    fn compress(&self, input: &[u8], out: &mut Vec<u8>) -> bool;
    fn decompress(&self, input: &[u8], raw_len: usize, out: &mut Vec<u8>);
}

pub trait DiskMeter: Send + Sync {
    fn admit(&self, bytes: u64) -> bool;
    fn release(&self, bytes: u64);
}

pub trait SpillStore: std::fmt::Debug + Send {
    fn write_slab(&mut self, slab: &EncodedSlab) -> Result<DiskSlabHandle, SpillError>;
    fn read_slab(&mut self, handle: DiskSlabHandle) -> EncodedSlab;
    fn peek_slab(&self, handle: DiskSlabHandle) -> EncodedSlab;
    fn disk_bytes(&self) -> u64;
    fn active_segments(&self) -> usize;
}
