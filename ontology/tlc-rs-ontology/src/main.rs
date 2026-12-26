#![forbid(unsafe_code)]

use std::sync::Arc;

#[global_allocator]
static ALLOCATOR: tla_cli::allocator::Counting = tla_cli::allocator::Counting;

fn main() {
    let _ = tla_sema::ontology_port::install_ontology_port(Arc::new(tla_ontology::OxrdfExporter));
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();
    let code = tla_cli::run(args);
    std::process::exit(code);
}
