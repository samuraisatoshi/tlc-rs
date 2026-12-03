//! `tlc-rs`: o verificador de modelos TLA+ em Rust, com a linha de comando do `tlc2.TLC`.

/// O alocador que conta os bytes vivos para o limite `--tlcrs-max-memory` (a conta só liga quando
/// há limite de memória pedido).
#[global_allocator]
static ALLOCATOR: tla_cli::allocator::Counting = tla_cli::allocator::Counting;

fn main() {
    let args = std::env::args_os()
        .skip(1)
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();
    let code = tla_cli::run(args);
    std::process::exit(code);
}
