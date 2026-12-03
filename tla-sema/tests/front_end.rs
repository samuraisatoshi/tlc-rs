//! O front-end da análise semântica sobre especificações pequenas gravadas numa pasta temporária,
//! sem Java: o veredito, o texto que o SANY escreve e a forma do grafo.

use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use tla_sema::analysis::analyze_for_oracle;
use tla_sema::spec::Verdict;

/// O módulo gravado e a pasta dele, que o teste apaga ao terminar (inclusive quando falha).
struct TempModule(PathBuf);

impl Deref for TempModule {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempModule {
    fn drop(&mut self) {
        if let Some(dir) = self.0.parent() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

fn write_module(name: &str, text: &str) -> TempModule {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "tla-sema-test-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("criar a pasta temporária");
    let path = dir.join(format!("{name}.tla"));
    std::fs::write(&path, text).expect("gravar o módulo");
    TempModule(path)
}

#[test]
fn a_plain_module_is_accepted_and_its_graph_starts_at_the_root() {
    let path = write_module(
        "Plain",
        "---- MODULE Plain ----\nVARIABLE x\nInit == x = 0\n====\n",
    );
    let report = analyze_for_oracle(&path);
    assert_eq!(report.verdict, Verdict::Accepted);
    assert_eq!(
        report.stdout,
        "Parsing file <SPECDIR>/Plain.tla\nSemantic processing of module Plain\n"
    );
    let graph = report.graph.expect("grafo da especificação aceita");
    assert!(graph.starts_with("#root\tPlain\n"));
    assert!(graph.ends_with(&format!("#unreferenced\t{}\n", unreferenced(&graph))));
}

fn unreferenced(graph: &str) -> String {
    graph
        .lines()
        .rev()
        .find_map(|line| line.strip_prefix("#unreferenced\t"))
        .expect("contagem")
        .to_string()
}

#[test]
fn extending_a_standard_module_analyzes_it_first() {
    let path = write_module(
        "UsesNaturals",
        "---- MODULE UsesNaturals ----\nEXTENDS Naturals\nOne == 1 + 1\n====\n",
    );
    let report = analyze_for_oracle(&path);
    assert_eq!(report.verdict, Verdict::Accepted);
    assert_eq!(
        report.stdout,
        "Parsing file <SPECDIR>/UsesNaturals.tla\nParsing file <TMP>/Naturals.tla\n\
         Semantic processing of module Naturals\nSemantic processing of module UsesNaturals\n"
    );
}

#[test]
fn an_unknown_operator_is_a_semantic_error_with_its_position() {
    let path = write_module(
        "Broken",
        "---- MODULE Broken ----\nVARIABLE x\nNext == x' = x + 1\n====\n",
    );
    let report = analyze_for_oracle(&path);
    assert_eq!(report.verdict, Verdict::SemanticError);
    assert!(report.graph.is_none());
    assert!(report.stdout.contains(
        "line 3, col 16 to line 3, col 16 of module Broken\n\nCould not find declaration or definition of symbol '+'.\n"
    ));
    assert!(report
        .stdout
        .contains("Couldn't resolve infix operator symbol `+'."));
}

#[test]
fn a_missing_module_stops_the_loading_with_the_abort_text() {
    let path = write_module(
        "NeedsMissing",
        "---- MODULE NeedsMissing ----\nEXTENDS NoSuchModule\n====\n",
    );
    let report = analyze_for_oracle(&path);
    assert_eq!(report.verdict, Verdict::ParseFailed);
    assert!(report.stdout.contains(
        "Cannot find source file for module NoSuchModule imported in module NeedsMissing."
    ));
    assert!(report
        .stderr
        .starts_with("File does not exist: <SPECDIR>/NoSuchModule.tla"));
}

#[test]
fn a_file_name_that_differs_from_the_module_name_is_rejected() {
    let path = write_module("FileName", "---- MODULE OtherName ----\n====\n");
    let report = analyze_for_oracle(&path);
    assert_eq!(report.verdict, Verdict::ParseFailed);
    assert!(report.stdout.contains(
        "File name 'FileName' does not match the name 'OtherName' of the top level module it contains."
    ));
}

#[test]
fn analyzing_twice_gives_the_same_report() {
    let path = write_module(
        "Twice",
        "---- MODULE Twice ----\nEXTENDS Naturals\nf[x \\in Nat] == x\n====\n",
    );
    let first = analyze_for_oracle(&path);
    let second = analyze_for_oracle(&path);
    assert_eq!(first.stdout, second.stdout);
    assert_eq!(first.graph, second.graph);
}
