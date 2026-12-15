use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_foundation::NSString;
use objc2_metal::{
    MTLCommandQueue, MTLCompileOptions, MTLCreateSystemDefaultDevice, MTLDevice, MTLLibrary,
    MTLMathMode,
};

use crate::error::{MetalError, MetalResult};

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
