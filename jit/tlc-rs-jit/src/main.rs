use tla_flat::{Compiled, Engine};
use tla_jit::Jit;

#[global_allocator]
static ALLOCATOR: tla_cli::allocator::Counting = tla_cli::allocator::Counting;

fn jit_engine(compiled: Compiled) -> Result<Box<dyn Engine>, String> {
    Jit::new(compiled).map(|jit| Box::new(jit) as Box<dyn Engine>)
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn metal_engine(compiled: Compiled) -> Result<Box<dyn Engine>, String> {
    tla_metal::Metal::new(compiled).map(|metal| Box::new(metal) as Box<dyn Engine>)
}

fn metal_missing() -> Option<&'static str> {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        if tla_metal::available() {
            None
        } else {
            Some("no Metal device on this host")
        }
    }
    #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
    {
        Some("the Metal backend needs macOS aarch64")
    }
}

fn main() {
    let metal = std::env::var("TLCRS_ENGINE").ok().as_deref() == Some("metal");
    if metal {
        if let Some(reason) = metal_missing() {
            eprintln!("Error: {reason}.");
            std::process::exit(1);
        }
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        tla_cli::install_engine(metal_engine);
        #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
        {
            eprintln!("Error: the Metal backend needs macOS aarch64.");
            std::process::exit(1);
        }
    } else {
        tla_cli::install_engine(jit_engine);
    }
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();
    let code = tla_cli::run(args);
    std::process::exit(code);
}
