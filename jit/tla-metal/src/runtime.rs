use std::thread;
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_foundation::NSString;
use objc2_metal::{
    MTLCommandBuffer, MTLCommandBufferStatus, MTLCommandQueue, MTLCompileOptions,
    MTLComputePipelineState, MTLCreateSystemDefaultDevice, MTLDevice, MTLLibrary, MTLMathMode,
};

use crate::error::{MetalError, MetalResult};

const DEFAULT_LEVEL_MS: u64 = 120_000;
const SPIN_BEFORE_SLEEP: u32 = 50_000;
const SLEEP_US: u64 = 50;

#[derive(Clone)]
pub struct Device {
    raw: Retained<ProtocolObject<dyn MTLDevice>>,
}

impl Device {
    pub fn system() -> MetalResult<Device> {
        let Some(raw) = MTLCreateSystemDefaultDevice() else {
            return Err(MetalError::Device("no Metal device".into()));
        };
        Ok(Device { raw })
    }

    pub fn name(&self) -> String {
        self.raw.name().to_string()
    }

    pub fn raw(&self) -> &ProtocolObject<dyn MTLDevice> {
        &self.raw
    }

    pub fn queue(&self) -> MetalResult<Retained<ProtocolObject<dyn MTLCommandQueue>>> {
        self.raw
            .newCommandQueue()
            .ok_or_else(|| MetalError::Device("Metal refused a command queue".into()))
    }

    pub fn compile(&self, source: &str) -> MetalResult<Retained<ProtocolObject<dyn MTLLibrary>>> {
        let text = NSString::from_str(source);
        let options = MTLCompileOptions::new();
        options.setMathMode(MTLMathMode::Safe);
        self.raw
            .newLibraryWithSource_options_error(&text, Some(&options))
            .map_err(|error| MetalError::Compile(error.localizedDescription().to_string()))
    }
}

pub fn available() -> bool {
    MTLCreateSystemDefaultDevice().is_some()
}

pub fn compile_source(source: &str) -> MetalResult<()> {
    let device = Device::system()?;
    let _ = device.compile(source)?;
    Ok(())
}

pub(crate) fn level_timeout_ms() -> u64 {
    match std::env::var("TLCRS_METAL_LEVEL_MS") {
        Ok(text) => text.parse().unwrap_or(DEFAULT_LEVEL_MS).max(1),
        Err(_) => DEFAULT_LEVEL_MS,
    }
}

pub(crate) fn threadgroup_width(
    pipeline: &ProtocolObject<dyn MTLComputePipelineState>,
    n: usize,
) -> usize {
    let max = pipeline.maxTotalThreadsPerThreadgroup().clamp(1, 256);
    max.min(n.max(1))
}

pub(crate) fn wait_level(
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

pub fn prelude() -> &'static str {
    r#"#include <metal_stdlib>
using namespace metal;

inline long tlcrs_div_floor(int a, int b) {
    if (b == 0) return 0x7fffffff;
    long q = (long)a / (long)b;
    long r = (long)a % (long)b;
    if (r != 0 && ((r < 0) != (b < 0))) q -= 1;
    return q;
}

inline long tlcrs_mod_pos(int a, int b) {
    if (b <= 0) return 0x7fffffff;
    long r = (long)a % (long)b;
    if (r < 0) r += b;
    return r;
}
"#
}
