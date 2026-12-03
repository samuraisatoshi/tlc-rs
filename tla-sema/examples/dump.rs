//! Escreve, no formato do oráculo, o que a análise nova produz para uma especificação:
//! `cargo run -p tla-sema --example dump -- <arquivo.tla>`. Com `--intern` antes do arquivo, escreve
//! a tabela de nomes internados no formato de `InternDump.java`.

use std::fmt::Write;

use tla_sema::analysis::analyze_for_oracle;
use tla_sema::export::escape;
use tla_sema::spec::Verdict;

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let intern = args.first().map(String::as_str) == Some("--intern");
    if intern {
        args.remove(0);
    }
    let path = args.first().expect("uso: dump [--intern] <arquivo.tla>");
    let report = analyze_for_oracle(std::path::Path::new(path));
    if intern {
        println!("#verdict\t{}", report.verdict.text());
        println!("#intern\t{}", report.intern_table.len());
        for (tok, name) in &report.intern_table {
            println!("{tok}\t{}", escape(name));
        }
        println!("#end");
        return;
    }
    match &report.verdict {
        Verdict::Defect(message) => {
            println!("#defect\t{}", escape(message));
            return;
        }
        Verdict::Exception { class, message } => eprintln!("# exceção de Java: {class}: {message}"),
        _ => {}
    }
    let mut out = String::new();
    let _ = writeln!(out, "#stdout\t{}", escape(&report.stdout));
    if !report.stderr.is_empty() {
        let _ = writeln!(out, "#stderr\t{}", escape(&report.stderr));
    }
    let _ = writeln!(out, "#verdict\t{}", report.verdict.text());
    if let Some(graph) = &report.graph {
        out.push_str(graph);
    }
    out.push_str("#end\n");
    print!("{out}");
}
