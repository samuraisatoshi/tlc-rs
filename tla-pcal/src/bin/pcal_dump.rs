//! Depuração da T07: imprime o AST do algoritmo de uma spec, ou o texto de um arquivo
//! normalizado (sem espaço fora das cadeias).

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--normalize") {
        let path = args.get(1).expect("caminho do arquivo");
        let text = std::fs::read_to_string(path).expect("ler o arquivo");
        println!("{}", tla_pcal::normalize_ast(&text));
        return;
    }
    let path = args.first().expect("caminho da spec");
    let text = std::fs::read_to_string(path).expect("ler a spec");
    match tla_pcal::parse::parse_algorithm(&text) {
        Ok((ast, fair)) => {
            let fairness = if fair { "wf" } else { "" };
            let module = format!(
                "------ MODULE AST -------\nEXTENDS TLC\nfairness == \"{fairness}\"\n \nast == \n{}\n==========================\n",
                ast.dump()
            );
            println!("{}", tla_pcal::normalize_ast(&module));
        }
        Err(error) => {
            eprintln!("erro: {error}");
            std::process::exit(1);
        }
    }
}
