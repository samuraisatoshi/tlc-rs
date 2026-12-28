use std::sync::{Arc, Once};

use tla_flat::{Compiled, Engine};
use tla_jit::Jit;

static INSTALLED: Once = Once::new();

fn jit_engine(compiled: Compiled) -> Result<Box<dyn Engine>, String> {
    Jit::new(compiled).map(|jit| Box::new(jit) as Box<dyn Engine>)
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn metal_engine(compiled: Compiled) -> Result<Box<dyn Engine>, String> {
    tla_metal::Metal::new(compiled).map(|metal| Box::new(metal) as Box<dyn Engine>)
}

pub fn install_default_adapters() {
    INSTALLED.call_once(|| {
        crate::request::install_engine(jit_engine);
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        if tla_metal::available() {
            crate::request::install_metal_engine(metal_engine);
        }
        let _ = tla_value::exact_num::install_exact_port(Arc::new(tla_ext::BigRationalAdapter));
        let _ =
            tla_sema::ontology_port::install_ontology_port(Arc::new(tla_ontology::OxrdfExporter));
    });
}
