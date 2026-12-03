//! xtask do tla-rs: runner do oráculo (o jar pinado do TLC 2.19), normalizador e relatório de
//! paridade (CD-TLARS-001). Uso: `cargo xtask help`.

mod app;
mod cli;
mod domain;
mod infra;

fn main() {
    let code = match cli::run(std::env::args().skip(1).collect()) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("erro: {error}");
            error.exit_code()
        }
    };
    std::process::exit(code);
}
