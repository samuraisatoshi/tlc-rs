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
use tla_value::Fp64;

use crate::error::{MetalError, MetalResult};
use crate::runtime::{prelude, Device};

const DEFAULT_LEVEL_MS: u64 = 120_000;
const SPIN_BEFORE_SLEEP: u32 = 50_000;
const SLEEP_US: u64 = 50;

#[repr(C)]
#[derive(Clone, Copy)]
struct FpArgs {
    n: u32,
    slots: u32,
    max_bytes: u32,
    _pad: u32,
    irred: u64,
}

pub struct FingerprintKernel {
    device: Device,
    queue: Retained<ProtocolObject<dyn MTLCommandQueue>>,
    pipeline: Retained<ProtocolObject<dyn MTLComputePipelineState>>,
    tables: Retained<ProtocolObject<dyn MTLBuffer>>,
    ops: Retained<ProtocolObject<dyn MTLBuffer>>,
    blob: Retained<ProtocolObject<dyn MTLBuffer>>,
    states_buf: Option<(Retained<ProtocolObject<dyn MTLBuffer>>, usize)>,
    out_buf: Option<(Retained<ProtocolObject<dyn MTLBuffer>>, usize)>,
    args_buf: Retained<ProtocolObject<dyn MTLBuffer>>,
    slots: u32,
    max_bytes: u32,
    irred: u64,
}

impl FingerprintKernel {
    pub fn new(
        fp64: &Fp64,
        ops: &[u32],
        blob: &[u8],
        max_bytes: u32,
        slots: u32,
    ) -> MetalResult<FingerprintKernel> {
        let device = Device::system()?;
        let queue = device.queue()?;
        let mut source = String::from(prelude());
        source.push_str(FP_SOURCE);
        let library = device.compile(&source)?;
        let name = NSString::from_str("fingerprint_level");
        let function = library
            .newFunctionWithName(&name)
            .ok_or_else(|| MetalError::Compile("the fingerprint_level kernel is missing".into()))?;
        let pipeline = device
            .raw()
            .newComputePipelineStateWithFunction_error(&function)
            .map_err(|error| MetalError::Compile(error.localizedDescription().to_string()))?;
        let tables = buffer_bytes(&device, 8 * 256 * 8)?;
        let flat: Vec<u64> = fp64.byte_tables().iter().flatten().copied().collect();
        write_words(&tables, &flat);
        let ops_buf = buffer_bytes(&device, ops.len().max(1) * 4)?;
        write_u32s(&ops_buf, ops);
        let blob_buf = buffer_bytes(&device, blob.len().max(1))?;
        if !blob.is_empty() {
            write_bytes(&blob_buf, blob);
        }
        let args_buf = buffer_bytes(&device, std::mem::size_of::<FpArgs>())?;
        Ok(FingerprintKernel {
            device,
            queue,
            pipeline,
            tables,
            ops: ops_buf,
            blob: blob_buf,
            states_buf: None,
            out_buf: None,
            args_buf,
            slots,
            max_bytes,
            irred: fp64.irred_poly(),
        })
    }

    pub fn fingerprint(
        &mut self,
        states: &[u64],
        out: &mut Vec<u64>,
    ) -> MetalResult<()> {
        out.clear();
        if states.is_empty() {
            return Ok(());
        }
        if !states.len().is_multiple_of(self.slots as usize) {
            return Err(MetalError::Device(
                "fingerprint state length is not a multiple of the slot count".into(),
            ));
        }
        let n = states.len() / self.slots as usize;
        self.ensure(states.len(), n)?;
        let (states_buf, _) = self.states_buf.as_ref().expect("states");
        let (out_buf, _) = self.out_buf.as_ref().expect("out");
        write_words(states_buf, states);
        let args = FpArgs {
            n: n as u32,
            slots: self.slots,
            max_bytes: self.max_bytes,
            _pad: 0,
            irred: self.irred,
        };
        write_plain(&self.args_buf, &args);
        let command = self
            .queue
            .commandBuffer()
            .ok_or_else(|| MetalError::Device("Metal refused a command buffer".into()))?;
        let encoder = command
            .computeCommandEncoder()
            .ok_or_else(|| MetalError::Device("Metal refused a compute encoder".into()))?;
        encoder.setComputePipelineState(&self.pipeline);
        unsafe {
            encoder.setBuffer_offset_atIndex(Some(states_buf), 0, 0);
            encoder.setBuffer_offset_atIndex(Some(out_buf), 0, 1);
            encoder.setBuffer_offset_atIndex(Some(&self.ops), 0, 2);
            encoder.setBuffer_offset_atIndex(Some(&self.blob), 0, 3);
            encoder.setBuffer_offset_atIndex(Some(&self.tables), 0, 4);
            encoder.setBuffer_offset_atIndex(Some(&self.args_buf), 0, 5);
        }
        encoder.dispatchThreads_threadsPerThreadgroup(
            MTLSize {
                width: n,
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
        out.extend_from_slice(&read_words(out_buf, n));
        Ok(())
    }

    fn ensure(&mut self, state_words: usize, outs: usize) -> MetalResult<()> {
        if self
            .states_buf
            .as_ref()
            .map(|(_, cap)| *cap < state_words)
            .unwrap_or(true)
        {
            self.states_buf = Some((
                buffer_bytes(&self.device, state_words.max(1) * 8)?,
                state_words.max(1),
            ));
        }
        if self
            .out_buf
            .as_ref()
            .map(|(_, cap)| *cap < outs)
            .unwrap_or(true)
        {
            self.out_buf = Some((buffer_bytes(&self.device, outs.max(1) * 8)?, outs.max(1)));
        }
        Ok(())
    }
}

fn buffer_bytes(device: &Device, bytes: usize) -> MetalResult<Retained<ProtocolObject<dyn MTLBuffer>>> {
    device
        .raw()
        .newBufferWithLength_options(bytes.max(16), MTLResourceOptions::StorageModeShared)
        .ok_or_else(|| MetalError::Device("Metal refused a shared buffer".into()))
}

fn write_words(buffer: &ProtocolObject<dyn MTLBuffer>, words: &[u64]) {
    let ptr = buffer.contents().as_ptr() as *mut u64;
    unsafe {
        std::ptr::copy_nonoverlapping(words.as_ptr(), ptr, words.len());
    }
}

fn write_u32s(buffer: &ProtocolObject<dyn MTLBuffer>, words: &[u32]) {
    let ptr = buffer.contents().as_ptr() as *mut u32;
    unsafe {
        std::ptr::copy_nonoverlapping(words.as_ptr(), ptr, words.len());
    }
}

fn write_bytes(buffer: &ProtocolObject<dyn MTLBuffer>, bytes: &[u8]) {
    let ptr = buffer.contents().as_ptr() as *mut u8;
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
    }
}

fn write_plain<T>(buffer: &ProtocolObject<dyn MTLBuffer>, value: &T) {
    let ptr = buffer.contents().as_ptr() as *mut u8;
    unsafe {
        std::ptr::copy_nonoverlapping(
            (value as *const T) as *const u8,
            ptr,
            std::mem::size_of::<T>(),
        );
    }
}

fn read_words(buffer: &ProtocolObject<dyn MTLBuffer>, count: usize) -> Vec<u64> {
    let ptr = buffer.contents().as_ptr() as *const u64;
    unsafe { std::slice::from_raw_parts(ptr, count).to_vec() }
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

const FP_SOURCE: &str = r#"
constant uint OP_END = 0u;
constant uint OP_BYTES = 1u;
constant uint OP_INT = 2u;
constant uint OP_BOOL = 3u;
constant uint OP_ENUM = 4u;
constant uint OP_SUBSET = 5u;
constant uchar KIND_BOOL = 0;
constant uchar KIND_INT = 1;
constant uchar KIND_SET = 5;

struct FpArgs {
    uint n;
    uint slots;
    uint max_bytes;
    uint pad;
    ulong irred;
};

inline ulong slice_n(device const ulong* tables, ulong fp, ulong x, uint n) {
    ulong y = fp ^ x;
    ulong out = (n >= 8u) ? 0ul : (fp >> (8u * n));
    for (uint i = 0u; i < n; i++) {
        uint byte = (uint)((y >> (8u * i)) & 0xfful);
        out ^= tables[(n - 1u - i) * 256u + byte];
    }
    return out;
}

inline ulong extend_bytes(
    device const ulong* tables,
    ulong fp,
    thread const uchar* bytes,
    uint len
) {
    uint at = 0u;
    while (len - at >= 8u) {
        ulong word = 0ul;
        for (uint i = 0u; i < 8u; i++) {
            word |= ((ulong)bytes[at + i]) << (8u * i);
        }
        fp = slice_n(tables, fp, word, 8u);
        at += 8u;
    }
    uint rem = len - at;
    if (rem == 0u) return fp;
    ulong word = 0ul;
    for (uint i = 0u; i < rem; i++) {
        word |= ((ulong)bytes[at + i]) << (8u * i);
    }
    return slice_n(tables, fp, word, rem);
}

inline void emit_bytes(thread uchar* out, thread uint* pos, device const uchar* src, uint off, uint len) {
    for (uint i = 0u; i < len; i++) {
        out[*pos + i] = src[off + i];
    }
    *pos += len;
}

kernel void fingerprint_level(
    device const ulong* states [[buffer(0)]],
    device ulong* out [[buffer(1)]],
    device const uint* ops [[buffer(2)]],
    device const uchar* blob [[buffer(3)]],
    device const ulong* tables [[buffer(4)]],
    constant FpArgs& args [[buffer(5)]],
    uint gid [[thread_position_in_grid]]
) {
    if (gid >= args.n) return;
    thread uchar local_out[4096];
    uint pos = 0u;
    uint cursor = 0u;
    device const ulong* row = states + gid * args.slots;
    while (true) {
        uint code = ops[cursor];
        cursor += 1u;
        if (code == OP_END) break;
        if (code == OP_BYTES) {
            uint off = ops[cursor];
            uint len = ops[cursor + 1u];
            cursor += 2u;
            emit_bytes(local_out, &pos, blob, off, len);
        } else if (code == OP_INT) {
            uint at = ops[cursor];
            cursor += 1u;
            int value = (int)(long)row[at];
            local_out[pos] = KIND_INT;
            local_out[pos + 1u] = (uchar)(value & 0xff);
            local_out[pos + 2u] = (uchar)((value >> 8) & 0xff);
            local_out[pos + 3u] = (uchar)((value >> 16) & 0xff);
            local_out[pos + 4u] = (uchar)((value >> 24) & 0xff);
            pos += 5u;
        } else if (code == OP_BOOL) {
            uint at = ops[cursor];
            cursor += 1u;
            local_out[pos] = KIND_BOOL;
            local_out[pos + 1u] = row[at] != 0ul ? (uchar)'t' : (uchar)'f';
            pos += 2u;
        } else if (code == OP_ENUM) {
            uint at = ops[cursor];
            uint base = ops[cursor + 1u];
            uint count = ops[cursor + 2u];
            uint index_off = ops[cursor + 3u];
            cursor += 4u;
            uint index = (uint)row[at];
            if (index >= count) {
                out[gid] = 0ul;
                return;
            }
            uint end = *((device const uint*)(blob + index_off) + index);
            uint start = index == 0u ? base : *((device const uint*)(blob + index_off) + (index - 1u));
            emit_bytes(local_out, &pos, blob, start, end - start);
        } else if (code == OP_SUBSET) {
            uint at = ops[cursor];
            uint count = ops[cursor + 1u];
            uint base = ops[cursor + 2u];
            uint index_off = ops[cursor + 3u];
            cursor += 4u;
            uint chosen = 0u;
            uint words = (count + 63u) / 64u;
            for (uint w = 0u; w < words; w++) {
                chosen += popcount(row[at + w]);
            }
            local_out[pos] = KIND_SET;
            local_out[pos + 1u] = (uchar)(chosen & 0xffu);
            local_out[pos + 2u] = (uchar)((chosen >> 8) & 0xffu);
            local_out[pos + 3u] = (uchar)((chosen >> 16) & 0xffu);
            local_out[pos + 4u] = (uchar)((chosen >> 24) & 0xffu);
            pos += 5u;
            for (uint i = 0u; i < count; i++) {
                ulong bit = (row[at + (i / 64u)] >> (i % 64u)) & 1ul;
                if (bit == 0ul) continue;
                uint end = *((device const uint*)(blob + index_off) + i);
                uint start = i == 0u ? base : *((device const uint*)(blob + index_off) + (i - 1u));
                emit_bytes(local_out, &pos, blob, start, end - start);
            }
        } else {
            out[gid] = 0ul;
            return;
        }
        if (pos > args.max_bytes) {
            out[gid] = 0ul;
            return;
        }
    }
    out[gid] = extend_bytes(tables, args.irred, local_out, pos);
}
"#;
