//! As fixtures do relatório de rótulos: o que o `pcal.trans -reportLabels -nocfg` escreve.

use super::report_labels;

fn report(text: &str) -> String {
    report_labels(text, "T.tla").expect("relatório")
}

/// Sem rótulo acrescentado a seção não sai: só as quatro linhas do jar.
#[test]
fn an_algorithm_with_every_label_prints_only_the_four_lines() {
    let text = "--algorithm T\nbegin\n  a : skip;\nend algorithm\n";
    assert_eq!(
        report(text),
        concat!(
            "pcal.trans Version 1.11 of 31 December 2020\n",
            "Parsing completed.\n",
            "Translation completed.\n",
            "New file T.tla written.\n"
        )
    );
}

/// Um rótulo acrescentado sai no singular, com a linha e a coluna 1-based do comando.
#[test]
fn one_added_label_is_reported_in_the_singular_with_its_position() {
    let text = concat!(
        "--algorithm T\n",
        "variables x = 0 ;\n",
        "begin\n",
        "  while (x < 1) do\n",
        "    x := x + 1\n",
        "  end while\n",
        "end algorithm\n"
    );
    let out = report(text);
    assert!(
        out.contains("The following label was added:\n  Lbl_1 at line 4, column 3\n"),
        "{out}"
    );
    assert!(out.contains("Parsing completed.\n"), "{out}");
}

/// O jar imprime o nome do arquivo, não o do módulo: `Bug156/FindOp.tla` vira `FindOp.tla`.
#[test]
fn the_new_file_name_comes_from_the_input_file() {
    let text = "---- MODULE Outro ----\n--algorithm T\nbegin\n  a : skip;\nend algorithm\n====\n";
    let out = report_labels(text, "Bug156/FindOp.tla").expect("relatório");
    assert!(out.ends_with("New file FindOp.tla written.\n"), "{out}");
}

/// O erro de `ParsingError` corta a saída depois do cabeçalho, sem `Parsing completed.`.
#[test]
fn a_parsing_error_prints_the_jar_block() {
    let text = "--algorithm T\nbegin\n  A::\n    skip;\nend algorithm\n";
    let out = report(text);
    assert_eq!(
        out,
        concat!(
            "pcal.trans Version 1.11 of 31 December 2020\n",
            "\nUnrecoverable error:\n",
            " -- Expected \":=\" but found \"skip\"\n",
            "    line 4, column 5.\n",
            "\n"
        )
    );
}

/// Um comando que veio de uma macro sai com a posição no corpo e a chamada: o jar guarda
/// `macroLine`/`macroCol` em 'AST.location'.
#[test]
fn a_label_inside_a_macro_reports_the_call_site() {
    let text = concat!(
        "--algorithm T\n",
        "variables x = 0 ;\n",
        "macro two() begin x := 1 ; x := 2 end macro ;\n",
        "begin\n",
        "  a : two() ;\n",
        "end algorithm\n"
    );
    let out = report(text);
    assert!(
        out.contains(
            "The following label was added:\n  Lbl_1 at line 3, column 28 of macro called at line 5, column 7\n"
        ),
        "{out}"
    );
}

/// Uma chamada a procedimento que o algoritmo não declara aborta a tradução.
#[test]
fn a_call_to_an_undeclared_procedure_stops_the_translation() {
    let text = concat!(
        "--algorithm T\n",
        "begin\n",
        "  a : call Nada(1) ;\n",
        "end algorithm\n"
    );
    let out = report(text);
    assert!(out.contains("Parsing completed.\n"), "{out}");
    assert!(
        out.contains(" -- Call of non-existent procedure Nada\n    at line 3, column 7.\n"),
        "{out}"
    );
    assert!(!out.contains("Translation completed."), "{out}");
}
