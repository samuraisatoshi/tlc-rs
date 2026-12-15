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
use tla_flat::{Compiled, Program};

use crate::emit::emit_program;
use crate::error::{MetalError, MetalResult};
use crate::runtime::{prelude, Device};

const MAX_SLOTS: u32 = 64;
const MAX_SCRATCH: u32 = 256;
const DEFAULT_LEVEL_MS: u64 = 120_000;
const SPIN_BEFORE_SLEEP: u32 = 50_000;
const SLEEP_US: u64 = 50;

#[repr(C)]
#[derive(Clone, Copy)]
struct ExpandArgs {
    n: u32,
    slots: u32,
    out_cap: u32,
    scratch: u32,
}

pub struct Level {
    pub successors: Vec<u64>,
    pub parents: Vec<u32>,
}

struct Scratch {
    states: Retained<ProtocolObject<dyn MTLBuffer>>,
    states_words: usize,
    next: Retained<ProtocolObject<dyn MTLBuffer>>,
    next_words: usize,
    parents: Retained<ProtocolObject<dyn MTLBuffer>>,
    parents_words: usize,
    counts: Retained<ProtocolObject<dyn MTLBuffer>>,
    errors: Retained<ProtocolObject<dyn MTLBuffer>>,
    args: Retained<ProtocolObject<dyn MTLBuffer>>,
}

pub struct ExpandKernel {
    device: Device,
    queue: Retained<ProtocolObject<dyn MTLCommandQueue>>,
    slots: u32,
    scratch: u32,
    pipeline: Retained<ProtocolObject<dyn MTLComputePipelineState>>,
    buffers: Option<Scratch>,
}

impl ExpandKernel {
    pub fn new(compiled: &Compiled) -> MetalResult<ExpandKernel> {
        if compiled.next.state_slots > MAX_SLOTS || compiled.next.scratch_slots > MAX_SCRATCH {
            return Err(MetalError::Emit(
                "the Metal expand kernel caps state at 64 slots and scratch at 256".into(),
            ));
        }
        let device = Device::system()?;
        let queue = device.queue()?;
        let source = expand_source(&compiled.next)?;
        let library = device.compile(&source)?;
        let name = NSString::from_str("expand_level");
        let function = library
            .newFunctionWithName(&name)
            .ok_or_else(|| MetalError::Compile("the expand_level kernel is missing".into()))?;
        let pipeline = device
            .raw()
            .newComputePipelineStateWithFunction_error(&function)
            .map_err(|error| MetalError::Compile(error.localizedDescription().to_string()))?;
        Ok(ExpandKernel {
            device,
            queue,
            slots: compiled.next.state_slots,
            scratch: compiled.next.scratch_slots,
            pipeline,
            buffers: None,
        })
    }

    pub fn slots(&self) -> usize {
        self.slots as usize
    }

    pub fn expand(&mut self, states: &[u64], out_cap: usize) -> MetalResult<Level> {
        if !states.len().is_multiple_of(self.slots as usize) {
            return Err(MetalError::Device(
                "the state buffer length is not a multiple of the slot count".into(),
            ));
        }
        let n = (states.len() / self.slots as usize) as u32;
        if n == 0 {
            return Ok(Level {
                successors: Vec::new(),
                parents: Vec::new(),
            });
        }
        let out_cap = out_cap.max(1) as u32;
        let next_words = (out_cap as usize)
            .checked_mul(self.slots as usize)
            .ok_or_else(|| MetalError::Device("the successor buffer is too large".into()))?;
        self.ensure_buffers(states.len(), next_words, out_cap as usize)?;
        let buffers = self.buffers.as_ref().expect("buffers after ensure");
        write_words(&buffers.states, states);
        write_words(&buffers.counts, &[0u64]);
        write_words(&buffers.errors, &[0u64]);
        let args = ExpandArgs {
            n,
            slots: self.slots,
            out_cap,
            scratch: self.scratch,
        };
        let mut args_words = [0u64; 2];
        unsafe {
            std::ptr::copy_nonoverlapping(
                (&args as *const ExpandArgs) as *const u8,
                args_words.as_mut_ptr() as *mut u8,
                std::mem::size_of::<ExpandArgs>(),
            );
        }
        write_words(&buffers.args, &args_words);
        let command = self
            .queue
            .commandBuffer()
            .ok_or_else(|| MetalError::Device("Metal refused a command buffer".into()))?;
        let encoder = command
            .computeCommandEncoder()
            .ok_or_else(|| MetalError::Device("Metal refused a compute encoder".into()))?;
        encoder.setComputePipelineState(&self.pipeline);
        unsafe {
            encoder.setBuffer_offset_atIndex(Some(&buffers.states), 0, 0);
            encoder.setBuffer_offset_atIndex(Some(&buffers.next), 0, 1);
            encoder.setBuffer_offset_atIndex(Some(&buffers.parents), 0, 2);
            encoder.setBuffer_offset_atIndex(Some(&buffers.counts), 0, 3);
            encoder.setBuffer_offset_atIndex(Some(&buffers.errors), 0, 4);
            encoder.setBuffer_offset_atIndex(Some(&buffers.args), 0, 5);
        }
        encoder.dispatchThreads_threadsPerThreadgroup(
            MTLSize {
                width: n as usize,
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
        let counts = read_words(&buffers.counts, 1);
        let errors = read_words(&buffers.errors, 1);
        let error_bits = errors[0] as u32;
        if error_bits != 0 {
            return Err(MetalError::Device(format!(
                "the expand kernel stopped with error bits {error_bits}"
            )));
        }
        let written = counts[0] as usize;
        if written > out_cap as usize {
            return Err(MetalError::Device(
                "the expand kernel wrote past the successor buffer".into(),
            ));
        }
        let parents = read_words(&buffers.parents, written)
            .into_iter()
            .map(|word| word as u32)
            .collect();
        Ok(Level {
            successors: read_words(&buffers.next, written * self.slots as usize),
            parents,
        })
    }

    fn ensure_buffers(
        &mut self,
        states_words: usize,
        next_words: usize,
        parents_words: usize,
    ) -> MetalResult<()> {
        let need_new = match &self.buffers {
            None => true,
            Some(buffers) => {
                buffers.states_words < states_words
                    || buffers.next_words < next_words
                    || buffers.parents_words < parents_words
            }
        };
        if !need_new {
            return Ok(());
        }
        let states = self.buffer_words(states_words.max(1))?;
        let next = self.buffer_words(next_words.max(1))?;
        let parents = self.buffer_words(parents_words.max(1))?;
        let counts = self.buffer_words(1)?;
        let errors = self.buffer_words(1)?;
        let args = self.buffer_words(2)?;
        self.buffers = Some(Scratch {
            states,
            states_words: states_words.max(1),
            next,
            next_words: next_words.max(1),
            parents,
            parents_words: parents_words.max(1),
            counts,
            errors,
            args,
        });
        Ok(())
    }

    fn buffer_words(&self, words: usize) -> MetalResult<Retained<ProtocolObject<dyn MTLBuffer>>> {
        let bytes = words.max(1).saturating_mul(8).max(16);
        self.device
            .raw()
            .newBufferWithLength_options(bytes, MTLResourceOptions::StorageModeShared)
            .ok_or_else(|| MetalError::Device("Metal refused a shared buffer".into()))
    }
}

fn expand_source(next: &Program) -> MetalResult<String> {
    let mut source = String::from(prelude());
    source.push('\n');
    source.push_str(&emit_program("next", next)?);
    source.push_str(
        r#"
struct ExpandArgs {
    uint n;
    uint slots;
    uint out_cap;
    uint scratch;
};

kernel void expand_level(
    device const ulong* states [[buffer(0)]],
    device ulong* next [[buffer(1)]],
    device ulong* parents [[buffer(2)]],
    device atomic_uint* counts [[buffer(3)]],
    device atomic_uint* errors [[buffer(4)]],
    constant ExpandArgs& args [[buffer(5)]],
    uint gid [[thread_position_in_grid]]
) {
    if (gid >= args.n) return;
    thread ulong state_local[64];
    thread ulong next_local[64];
    thread ulong scratch_local[256];
    thread ulong out_local[64 * 64];
    for (uint i = 0; i < args.slots; i++) {
        state_local[i] = states[gid * args.slots + i];
        next_local[i] = state_local[i];
    }
    for (uint i = 0; i < args.scratch; i++) scratch_local[i] = 0ul;
    uint emitted = 0;
    ulong status = next_run(state_local, next_local, scratch_local, out_local, &emitted, 64u);
    if ((status & 0x80000000ul) != 0ul) {
        atomic_fetch_or_explicit(errors, 1u, memory_order_relaxed);
        return;
    }
    for (uint e = 0; e < emitted; e++) {
        uint at = atomic_fetch_add_explicit(counts, 1u, memory_order_relaxed);
        if (at >= args.out_cap) {
            atomic_fetch_or_explicit(errors, 2u, memory_order_relaxed);
            return;
        }
        parents[at] = (ulong)gid;
        for (uint i = 0; i < args.slots; i++) {
            next[at * args.slots + i] = out_local[e * args.slots + i];
        }
    }
}
"#,
    );
    Ok(source)
}

fn write_words(buffer: &ProtocolObject<dyn MTLBuffer>, words: &[u64]) {
    let ptr = buffer.contents().as_ptr() as *mut u64;
    unsafe {
        std::ptr::copy_nonoverlapping(words.as_ptr(), ptr, words.len());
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
