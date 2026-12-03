//! Depuração: lê uma expressão da entrada padrão e imprime o dump de tokens no formato do jar.

use std::io::Read;

fn main() {
    let mut source = String::new();
    if let Err(error) = std::io::stdin().read_to_string(&mut source) {
        eprintln!("lendo a entrada: {error}");
        std::process::exit(1);
    }
    match tla_pcal::tokenize::tokenize_expression(&source) {
        Ok(expr) => println!("{}", expr.dump()),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
