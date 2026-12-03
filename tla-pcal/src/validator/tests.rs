//! As fixtures do validador: o que o `pcal.Validator` escreve e o aviso de divergência do
//! `SpecObj`, na ordem do jar.

use super::messages;

/// O módulo de teste é sempre o `T`.
fn said(text: &str) -> Vec<String> {
    messages(text, "T")
}

/// A parte do algoritmo, que é também o corpo da tradução usado no CRC do lado TLA.
fn algorithm_text(stmt: &str) -> String {
    format!("--algorithm T\nbegin\n  a : {stmt} ;\nend algorithm\n")
}

/// O módulo com os dois valores gravados na linha do `BEGIN TRANSLATION`.
fn module_text(pcal: &str, tla: &str, body: &str) -> String {
    format!(
        "---- MODULE T ----\n\\* BEGIN TRANSLATION (chksum(pcal) = \"{pcal}\" /\\ chksum(tla) = \"{tla}\")\n{body}\\* END TRANSLATION\n====\n"
    )
}

/// Os CRC32 que o jar teria gravado para este algoritmo e esta tradução.
fn correct(stmt: &str) -> (String, String) {
    let body = algorithm_text(stmt);
    let (ast, _) = crate::parse::parse_algorithm(&body).expect("parse");
    let translation: String = body.lines().collect();
    (
        crate::crc::checksum(&ast.dump()),
        crate::crc::checksum(&translation),
    )
}

/// Sem algoritmo, ou sem o bloco de tradução fechado, o validador não escreve nada.
#[test]
fn nothing_is_reported_without_an_algorithm() {
    assert!(said("---- MODULE A ----\nVARIABLE x\n====\n").is_empty());
    let unclosed = concat!(
        "---- MODULE A ----\n",
        "\\* BEGIN TRANSLATION\n",
        "--algorithm T\n",
        "begin skip end algorithm\n",
        "====\n"
    );
    assert!(said(unclosed).is_empty(), "sem END TRANSLATION");
}

/// Um comando sem rótulo faz o `GetAlgorithm` acrescentar um e escrever `Labels added.`.
#[test]
fn an_added_label_is_the_first_line_reported() {
    let text = concat!(
        "---- MODULE T ----\n",
        "\\* BEGIN TRANSLATION\n",
        "--algorithm T\n",
        "variables x = 0 ;\n",
        "begin\n",
        "  while (x < 1) do\n",
        "    x := x + 1\n",
        "  end while\n",
        "end algorithm\n",
        "\\* END TRANSLATION\n",
        "====\n"
    );
    assert_eq!(said(text), ["Labels added.".to_string()]);
}

/// Dois processos com a mesma variável: o `Disambiguate` renomeia e o gerador avisa, com prefixo.
#[test]
fn a_renamed_symbol_is_reported_with_the_warning_prefix() {
    let text = concat!(
        "---- MODULE T ----\n",
        "--algorithm T\n",
        "process P \\in {1}\n",
        "variables x = 0 ;\n",
        "begin\n",
        "  a : skip ;\n",
        "end process\n",
        "process Q \\in {2}\n",
        "variables x = 0 ;\n",
        "begin\n",
        "  b : skip ;\n",
        "end process\n",
        "end algorithm\n",
        "\\* BEGIN TRANSLATION\n",
        "\\* END TRANSLATION\n",
        "====\n"
    );
    assert_eq!(said(text), ["Warning: symbols were renamed.".to_string()]);
}

/// Com rótulo em cada comando e sem conflito de nome o validador fica calado.
#[test]
fn a_translated_algorithm_without_news_says_nothing() {
    let text = concat!(
        "---- MODULE T ----\n",
        "\\* BEGIN TRANSLATION\n",
        "--algorithm T\n",
        "begin\n",
        "  a : skip ;\n",
        "end algorithm\n",
        "\\* END TRANSLATION\n",
        "====\n"
    );
    assert!(said(text).is_empty());
}

/// Com os dois CRC32 certos não há aviso.
#[test]
fn matching_checksums_say_nothing() {
    let (pcal, tla) = correct("skip");
    let text = module_text(&pcal, &tla, &algorithm_text("skip"));
    assert!(said(&text).is_empty(), "{:?}", said(&text));
}

/// Só o CRC32 do algoritmo difere: o aviso do `PCAL_DIVERGENCE_EXISTS`.
#[test]
fn a_wrong_pcal_checksum_is_the_algorithm_warning() {
    let (_, tla) = correct("skip");
    let text = module_text("deadbeef", &tla, &algorithm_text("skip"));
    assert_eq!(
        said(&text),
        [
            "!! WARNING: The PlusCal algorithm in module T has changed since its last translation."
                .to_string()
        ]
    );
}

/// Só o CRC32 da tradução difere: o aviso do `TLA_DIVERGENCE_EXISTS`.
#[test]
fn a_wrong_tla_checksum_is_the_translation_warning() {
    let (pcal, _) = correct("skip");
    let text = module_text(&pcal, "deadbeef", &algorithm_text("skip"));
    assert_eq!(
        said(&text),
        [
            "!! WARNING: The TLA+ translation in module T has changed since its last translation."
                .to_string()
        ]
    );
}

/// Os dois diferem: o texto do jar, com o `filename` que ele mesmo escreve.
#[test]
fn both_wrong_is_the_two_part_warning_with_the_jar_typo() {
    let text = module_text("deadbeef", "deadbeef", &algorithm_text("skip"));
    assert_eq!(
        said(&text),
        ["!! WARNING: The PlusCal algorithm and its TLA+ translation in module T filename since the last translation."
            .to_string()]
    );
}

/// O padrão aceita `checksum(pluscal)` e `chksum(tla+)`, as formas longas do `CHECKSUM_PATTERN`.
#[test]
fn the_pattern_accepts_the_long_and_the_short_names() {
    let body = algorithm_text("skip");
    let text = format!(
        "---- MODULE T ----\n\\* BEGIN TRANSLATION (checksum(pluscal) = \"deadbeef\" /\\ chksum(tla+) = \"deadbeef\")\n{body}\\* END TRANSLATION\n====\n"
    );
    assert_eq!(said(&text).len(), 1, "{:?}", said(&text));
}

/// Com `\in STRING` nos dois lugares o padrão casa mas não há valor: nenhum aviso.
#[test]
fn the_in_string_form_does_not_compare() {
    let body = algorithm_text("skip");
    let text = format!(
        "---- MODULE T ----\n\\* BEGIN TRANSLATION (chksum(pcal) \\in STRING /\\ chksum(tla) \\in STRING)\n{body}\\* END TRANSLATION\n====\n"
    );
    assert!(said(&text).is_empty(), "{:?}", said(&text));
}

/// Sem `chksum` na linha do bloco o jar só registra `NO_PCAL_CHECKSUMS_EXIST`: nenhuma linha nova.
#[test]
fn without_a_checksum_no_warning_is_written() {
    let text = concat!(
        "---- MODULE T ----\n",
        "\\* BEGIN TRANSLATION\n",
        "--algorithm T\n",
        "begin\n",
        "  a : skip ;\n",
        "end algorithm\n",
        "\\* END TRANSLATION\n",
        "====\n"
    );
    assert!(said(text).is_empty(), "{:?}", said(text));
}

/// `new PcalSymTab(ast)` acumula `\nLabel <id> redefined ...` e lança o relatório antes do
/// `Disambiguate`: o jar escreve o bloco com a linha em branco depois do ` -- ` e nenhum aviso de
/// renomeação (medido com o jar pinado sobre este módulo: `line 8, column 7`).
#[test]
fn a_redefined_label_is_the_error_of_the_symbol_table() {
    let text = concat!(
        "---- MODULE T ----\n",
        "\\* BEGIN TRANSLATION\n",
        "(*\n",
        "--algorithm T\n",
        "variables x = 0 ;\n",
        "begin\n",
        "  a : x := 1 ;\n",
        "  a : x := 2 ;\n",
        "end algorithm\n",
        "*)\n",
        "\\* END TRANSLATION\n",
        "====\n"
    );
    assert_eq!(
        said(text),
        ["\nUnrecoverable error:\n -- \nLabel a redefined at line 8, column 7.\n".to_string()]
    );
}

/// `PcalTranslate.ExplodeCall` roda depois do `removeNameConflicts`: a chamada a um procedimento
/// que o algoritmo não declara vira o bloco com o `at` do `AST.location()` (medido no jar pinado
/// sobre este módulo: `line 7, column 7`).
#[test]
fn a_call_to_a_non_existent_procedure_is_the_translation_error() {
    let text = concat!(
        "---- MODULE T ----\n",
        "\\* BEGIN TRANSLATION\n",
        "(*\n",
        "--algorithm T\n",
        "variables x = 0 ;\n",
        "begin\n",
        "  a : call Nada(x) ;\n",
        "end algorithm\n",
        "*)\n",
        "\\* END TRANSLATION\n",
        "====\n"
    );
    assert_eq!(
        said(text),
        [
            "\nUnrecoverable error:\n -- Call of non-existent procedure Nada\n    at line 7, column 7.\n"
                .to_string()
        ]
    );
}

/// `PcalSymTab.ExtractVarDecl` com `InsertSym(GLOBAL, ...)` falhando: a variável global repetida
/// vira `Global variable <id> redefined at line <line>, column <col>` (medido no jar pinado sobre
/// este módulo: `line 5, column 21`).
#[test]
fn a_redefined_global_variable_is_the_error_of_the_symbol_table() {
    let text = concat!(
        "---- MODULE T ----\n",
        "\\* BEGIN TRANSLATION\n",
        "(*\n",
        "--algorithm T\n",
        "  variables x = 0 ; x = 1 ;\n",
        "  begin a: skip ;\n",
        "  end algorithm\n",
        "*)\n",
        "\\* END TRANSLATION\n",
        "====\n"
    );
    assert_eq!(
        said(text),
        [
            "\nUnrecoverable error:\n -- \nGlobal variable x redefined at line 5, column 21.\n"
                .to_string()
        ]
    );
}

/// `PcalTLAGen.GenAssign`: a atribuição a uma variável que o algoritmo não declara vira o bloco
/// com o `at` do `SingleAssign` (medido no jar pinado sobre este módulo: `line 13, column 24`).
/// O `;` que falta depois de `u = 24` engole `v \in 1 .. 50` no inicializador de `u`, então
/// `v` não é variável.
#[test]
fn an_assignment_to_an_undeclared_variable_is_the_generator_error() {
    let text = concat!(
        "---- MODULE T ----\n",
        "EXTENDS Integers\n",
        "\n",
        "(*\n",
        "\n",
        "--algorithm T\n",
        "{\n",
        "    variables u = 24  v \\in 1 .. 50;\n",
        "    {\n",
        "        print <<u, v>>;\n",
        "        while (u # 0) {\n",
        "            if (u < v) {\n",
        "                u := v || v := u\n",
        "            };\n",
        "            u := u - v ;\n",
        "        };\n",
        "        print <<\"have gcd\", v>>;\n",
        "    }\n",
        "}\n",
        "*)\n",
        "\\* BEGIN TRANSLATION\n",
        "VARIABLES u, v, pc\n",
        "\\* END TRANSLATION\n",
        "====\n"
    );
    assert_eq!(
        said(text),
        [
            "Labels added.".to_string(),
            "\nUnrecoverable error:\n -- Assignment to undeclared variable v\n    at line 13, column 24.\n"
                .to_string()
        ]
            );
}

/// `ParseAlgorithm.AddedMessagesError`: com rótulos digitados e um rótulo que o jar teria de
/// acrescentar, o jar recusa antes de escrever `Labels added.` (medido no jar pinado sobre este
/// módulo: `line 17, column 22`). A segunda atribuição a `water` no mesmo passo pede o rótulo.
#[test]
fn an_added_label_in_a_labelled_algorithm_is_the_missing_label_error() {
    let text = concat!(
        "---- MODULE T ----\n",
        "EXTENDS TLC, Integers\n",
        "\n",
        "(***************************************************************************\n",
        "--algorithm T {\n",
        "    variables big = 0, small = 0, action = \"nondet\";\n",
        "\n",
        "    process (FixWater = 1)\n",
        "      variables water = 0;\n",
        "      {\n",
        "        LB1: while (TRUE)\n",
        "          {\n",
        "            either { action := \"fill\"; big := 5; }\n",
        "                or {\n",
        "                     action := \"pour\";\n",
        "                     water := Min(3 - small, big);\n",
        "                     water := Min(3 - small, big);\n",
        "                     small := small + water;\n",
        "                   }\n",
        "          }\n",
        "      }\n",
        "}\n",
        "***************************************************************************)\n",
        "\\* BEGIN TRANSLATION\n",
        "VARIABLES big, small, action, water\n",
        "\\* END TRANSLATION\n",
        "====\n"
    );
    assert_eq!(
        said(text),
        [
            "\nUnrecoverable error:\n -- Missing label at the following location:\n     line 17, column 22.\n"
                .to_string()
        ]
    );
}
