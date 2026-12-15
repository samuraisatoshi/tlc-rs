use std::thread;
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_foundation::NSString;
use objc2_metal::{
    MTLBuffer, MTLCommandBuffer, MTLCommandBufferStatus, MTLCommandEncoder, MTLCommandQueue,
    MTLComputeCommandEncoder, MTLComputePipelineState, MTLDevice, MTLLibrary, MTLResourceOptions,
    MTLSize,
};

use crate::error::{MetalError, MetalResult};
use crate::runtime::{prelude, Device};

const DEFAULT_LEVEL_MS: u64 = 120_000;
const SPIN_BEFORE_SLEEP: u32 = 50_000;
const SLEEP_US: u64 = 50;
const MIN_CAPACITY: usize = 1 << 16;
const WORDS_PER_SLOT: usize = 3;

#[repr(C)]
#[derive(Clone, Copy)]
struct InsertArgs {
    n: u32,
    mask: u32,
}

pub struct VisitedTable {
    device: Device,
    queue: Retained<ProtocolObject<dyn MTLCommandQueue>>,
    pipeline: Retained<ProtocolObject<dyn MTLComputePipelineState>>,
    table: Retained<ProtocolObject<dyn MTLBuffer>>,
    capacity: usize,
    fps_buf: Option<(Retained<ProtocolObject<dyn MTLBuffer>>, usize)>,
    flags_buf: Option<(Retained<ProtocolObject<dyn MTLBuffer>>, usize)>,
    args_buf: Retained<ProtocolObject<dyn MTLBuffer>>,
    overflow: Retained<ProtocolObject<dyn MTLBuffer>>,
    len: u64,
}

impl VisitedTable {
    pub fn new(capacity_hint: usize) -> MetalResult<VisitedTable> {
        let capacity = capacity_hint
            .checked_next_power_of_two()
            .unwrap_or(MIN_CAPACITY)
            .max(MIN_CAPACITY);
        let device = Device::system()?;
        let queue = device.queue()?;
        let mut source = String::from(prelude());
        source.push_str(INSERT_SOURCE);
        let library = device.compile(&source)?;
        let name = NSString::from_str("insert_fps");
        let function = library
            .newFunctionWithName(&name)
            .ok_or_else(|| MetalError::Compile("the insert_fps kernel is missing".into()))?;
        let pipeline = device
            .raw()
            .newComputePipelineStateWithFunction_error(&function)
            .map_err(|error| MetalError::Compile(error.localizedDescription().to_string()))?;
        let table = buffer_u32(&device, capacity * WORDS_PER_SLOT)?;
        write_zeros_u32(&table, capacity * WORDS_PER_SLOT);
        let args_buf = buffer_u32(&device, 2)?;
        let overflow = buffer_u32(&device, 1)?;
        write_u32s(&overflow, &[0u32]);
        Ok(VisitedTable {
            device,
            queue,
            pipeline,
            table,
            capacity,
            fps_buf: None,
            flags_buf: None,
            args_buf,
            overflow,
            len: 0,
        })
    }

    pub fn len(&self) -> u64 {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn insert_batch(&mut self, fingerprints: &[u64], is_new: &mut Vec<bool>) -> MetalResult<()> {
        is_new.clear();
        if fingerprints.is_empty() {
            return Ok(());
        }
        if self.len as usize + fingerprints.len() > self.capacity * 7 / 10 {
            self.grow()?;
        }
        self.ensure_io(fingerprints.len())?;
        let (fps_buf, _) = self.fps_buf.as_ref().expect("fps buf");
        let (flags_buf, _) = self.flags_buf.as_ref().expect("flags buf");
        write_words(fps_buf, fingerprints);
        write_zeros_u64(flags_buf, fingerprints.len());
        write_u32s(&self.overflow, &[0u32]);
        let args = InsertArgs {
            n: fingerprints.len() as u32,
            mask: (self.capacity as u32).wrapping_sub(1),
        };
        write_u32s(&self.args_buf, &[args.n, args.mask]);
        let command = self
            .queue
            .commandBuffer()
            .ok_or_else(|| MetalError::Device("Metal refused a command buffer".into()))?;
        let encoder = command
            .computeCommandEncoder()
            .ok_or_else(|| MetalError::Device("Metal refused a compute encoder".into()))?;
        encoder.setComputePipelineState(&self.pipeline);
        unsafe {
            encoder.setBuffer_offset_atIndex(Some(fps_buf), 0, 0);
            encoder.setBuffer_offset_atIndex(Some(&self.table), 0, 1);
            encoder.setBuffer_offset_atIndex(Some(flags_buf), 0, 2);
            encoder.setBuffer_offset_atIndex(Some(&self.overflow), 0, 3);
            encoder.setBuffer_offset_atIndex(Some(&self.args_buf), 0, 4);
        }
        encoder.dispatchThreads_threadsPerThreadgroup(
            MTLSize {
                width: fingerprints.len(),
                height: 1,
                depth: 1,
            },
            MTLSize {
                width: 1,
                height: 1,
                depth: 1,
            },
        );
        encoder.endEncoding();
        command.commit();
        wait_level(&command, level_timeout_ms())?;
        if read_u32s(&self.overflow, 1)[0] != 0 {
            return Err(MetalError::Device(
                "the Metal visited table overflowed during insert".into(),
            ));
        }
        let flags = read_words(flags_buf, fingerprints.len());
        let mut newly = std::collections::HashSet::with_capacity(fingerprints.len());
        for (index, flag) in flags.iter().enumerate() {
            if *flag != 0 {
                newly.insert(fingerprints[index]);
            }
        }
        let mut seen = std::collections::HashSet::with_capacity(newly.len());
        is_new.reserve(fingerprints.len());
        for &fingerprint in fingerprints {
            let fresh = newly.contains(&fingerprint) && seen.insert(fingerprint);
            if fresh {
                self.len += 1;
            }
            is_new.push(fresh);
        }
        Ok(())
    }

    fn grow(&mut self) -> MetalResult<()> {
        let new_cap = self.capacity.saturating_mul(2).max(MIN_CAPACITY);
        let old = read_u32s(&self.table, self.capacity * WORDS_PER_SLOT);
        let table = buffer_u32(&self.device, new_cap * WORDS_PER_SLOT)?;
        write_zeros_u32(&table, new_cap * WORDS_PER_SLOT);
        let mask = new_cap - 1;
        let mut len = 0u64;
        for index in 0..self.capacity {
            let base = index * WORDS_PER_SLOT;
            if old[base + 2] == 0 {
                continue;
            }
            let lo = old[base];
            let hi = old[base + 1];
            let fp = (u64::from(hi) << 32) | u64::from(lo);
            let mut at = (fp as usize) & mask;
            loop {
                let slot = at * WORDS_PER_SLOT;
                if read_u32_at(&table, slot + 2) == 0 {
                    write_u32_at(&table, slot, lo);
                    write_u32_at(&table, slot + 1, hi);
                    write_u32_at(&table, slot + 2, 1);
                    len += 1;
                    break;
                }
                at = (at + 1) & mask;
            }
        }
        self.table = table;
        self.capacity = new_cap;
        self.len = len;
        Ok(())
    }

    fn ensure_io(&mut self, n: usize) -> MetalResult<()> {
        let need_fps = self
            .fps_buf
            .as_ref()
            .map(|(_, cap)| *cap < n)
            .unwrap_or(true);
        if need_fps {
            self.fps_buf = Some((buffer_words_u64(&self.device, n)?, n));
        }
        let need_flags = self
            .flags_buf
            .as_ref()
            .map(|(_, cap)| *cap < n)
            .unwrap_or(true);
        if need_flags {
            self.flags_buf = Some((buffer_words_u64(&self.device, n)?, n));
        }
        Ok(())
    }
}

fn buffer_u32(device: &Device, words: usize) -> MetalResult<Retained<ProtocolObject<dyn MTLBuffer>>> {
    let bytes = words.max(1).saturating_mul(4).max(16);
    device
        .raw()
        .newBufferWithLength_options(bytes, MTLResourceOptions::StorageModeShared)
        .ok_or_else(|| MetalError::Device("Metal refused a shared buffer".into()))
}

fn buffer_words_u64(
    device: &Device,
    words: usize,
) -> MetalResult<Retained<ProtocolObject<dyn MTLBuffer>>> {
    let bytes = words.max(1).saturating_mul(8).max(16);
    device
        .raw()
        .newBufferWithLength_options(bytes, MTLResourceOptions::StorageModeShared)
        .ok_or_else(|| MetalError::Device("Metal refused a shared buffer".into()))
}

fn write_u32s(buffer: &ProtocolObject<dyn MTLBuffer>, words: &[u32]) {
    let ptr = buffer.contents().as_ptr() as *mut u32;
    unsafe {
        std::ptr::copy_nonoverlapping(words.as_ptr(), ptr, words.len());
    }
}

fn write_zeros_u32(buffer: &ProtocolObject<dyn MTLBuffer>, words: usize) {
    let ptr = buffer.contents().as_ptr() as *mut u32;
    unsafe {
        std::ptr::write_bytes(ptr, 0, words);
    }
}

fn write_words(buffer: &ProtocolObject<dyn MTLBuffer>, words: &[u64]) {
    let ptr = buffer.contents().as_ptr() as *mut u64;
    unsafe {
        std::ptr::copy_nonoverlapping(words.as_ptr(), ptr, words.len());
    }
}

fn write_zeros_u64(buffer: &ProtocolObject<dyn MTLBuffer>, words: usize) {
    let ptr = buffer.contents().as_ptr() as *mut u64;
    unsafe {
        std::ptr::write_bytes(ptr, 0, words);
    }
}

fn read_words(buffer: &ProtocolObject<dyn MTLBuffer>, count: usize) -> Vec<u64> {
    let ptr = buffer.contents().as_ptr() as *const u64;
    unsafe { std::slice::from_raw_parts(ptr, count).to_vec() }
}

fn read_u32s(buffer: &ProtocolObject<dyn MTLBuffer>, count: usize) -> Vec<u32> {
    let ptr = buffer.contents().as_ptr() as *const u32;
    unsafe { std::slice::from_raw_parts(ptr, count).to_vec() }
}

fn read_u32_at(buffer: &ProtocolObject<dyn MTLBuffer>, index: usize) -> u32 {
    let ptr = buffer.contents().as_ptr() as *const u32;
    unsafe { *ptr.add(index) }
}

fn write_u32_at(buffer: &ProtocolObject<dyn MTLBuffer>, index: usize, value: u32) {
    let ptr = buffer.contents().as_ptr() as *mut u32;
    unsafe {
        *ptr.add(index) = value;
    }
}

fn level_timeout_ms() -> u64 {
    match std::env::var("TLCRS_METAL_LEVEL_MS") {
        Ok(text) => text.parse().unwrap_or(DEFAULT_LEVEL_MS).max(1),
        Err(_) => DEFAULT_LEVEL_MS,
    }
}

fn wait_level(
    command: &ProtocolObject<dyn MTLCommandBuffer>,
    limit_ms: u64,
) -> MetalResult<()> {
    let deadline = Instant::now() + Duration::from_millis(limit_ms);
    let slice = Duration::from_micros(SLEEP_US);
    let mut spins = 0u32;
    loop {
        match command.status() {
            MTLCommandBufferStatus::Completed => return Ok(()),
            MTLCommandBufferStatus::Error => {
                let detail = command
                    .error()
                    .map(|error| error.localizedDescription().to_string())
                    .unwrap_or_else(|| "Metal command buffer failed".into());
                return Err(MetalError::Device(detail));
            }
            _ => {
                if Instant::now() >= deadline {
                    return Err(MetalError::Hang { limit_ms });
                }
                spins = spins.saturating_add(1);
                if spins < SPIN_BEFORE_SLEEP {
                    std::hint::spin_loop();
                } else {
                    thread::sleep(slice);
                }
            }
        }
    }
}

const INSERT_SOURCE: &str = r#"
struct InsertArgs {
    uint n;
    uint mask;
};

kernel void insert_fps(
    device const ulong* fps [[buffer(0)]],
    device atomic_uint* table [[buffer(1)]],
    device ulong* flags [[buffer(2)]],
    device atomic_uint* overflow [[buffer(3)]],
    constant InsertArgs& args [[buffer(4)]],
    uint gid [[thread_position_in_grid]]
) {
    if (gid >= args.n) return;
    ulong key = fps[gid] == 0ul ? ~0ul : fps[gid];
    uint klo = (uint)(key & 0xfffffffful);
    uint khi = (uint)(key >> 32);
    uint slot = (uint)(key & (ulong)args.mask);
    uint cap = args.mask + 1u;
    for (uint i = 0u; i < cap; i++) {
        uint at = (slot + i) & args.mask;
        uint base = at * 3u;
        uint stamp = atomic_load_explicit(&table[base + 2u], memory_order_relaxed);
        if (stamp != 0u) {
            uint glo = atomic_load_explicit(&table[base], memory_order_relaxed);
            uint ghi = atomic_load_explicit(&table[base + 1u], memory_order_relaxed);
            uint wait = 0u;
            while (glo == 0u && ghi == 0u && wait < 1024u) {
                glo = atomic_load_explicit(&table[base], memory_order_relaxed);
                ghi = atomic_load_explicit(&table[base + 1u], memory_order_relaxed);
                wait += 1u;
            }
            if (glo == klo && ghi == khi) {
                flags[gid] = 0ul;
                return;
            }
            continue;
        }
        uint expected = 0u;
        bool won = atomic_compare_exchange_weak_explicit(
            &table[base + 2u], &expected, 1u, memory_order_relaxed, memory_order_relaxed);
        if (won) {
            atomic_store_explicit(&table[base], klo, memory_order_relaxed);
            atomic_store_explicit(&table[base + 1u], khi, memory_order_relaxed);
            flags[gid] = 1ul;
            return;
        }
        uint glo = atomic_load_explicit(&table[base], memory_order_relaxed);
        uint ghi = atomic_load_explicit(&table[base + 1u], memory_order_relaxed);
        uint spins = 0u;
        while ((glo == 0u && ghi == 0u) && spins < 1024u) {
            glo = atomic_load_explicit(&table[base], memory_order_relaxed);
            ghi = atomic_load_explicit(&table[base + 1u], memory_order_relaxed);
            spins += 1u;
        }
        if (glo == klo && ghi == khi) {
            flags[gid] = 0ul;
            return;
        }
    }
    atomic_fetch_or_explicit(overflow, 1u, memory_order_relaxed);
    flags[gid] = 0ul;
}
"#;
