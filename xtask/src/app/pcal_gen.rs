//! Régua do módulo TLA+ gerado pelo `pcal.trans` (cardtask CD-TLARS-010-T11).
//!
//! O jar reescreve o arquivo de entrada: a spec volta com o bloco `BEGIN TRANSLATION` no lugar do
//! algoritmo. O golden guarda esse texto por spec; a régua o compara com o do port, byte a byte.

use std::collections::BTreeMap;
use std::path::Path;

/// As linhas que o `pcal.trans` imprimiu para a spec.
pub const SAIDA_FILE: &str = "saida.txt";
/// O término, se o jar escreveu o módulo e, quando não escreveu, o motivo.
pub const ORACLE_FILE: &str = "oraculo.txt";
pub const README_FILE: &str = "README.md";

/// O marcador que só existe no arquivo já traduzido.
const TRANSLATION_MARKER: &str = "BEGIN TRANSLATION";

/// O estado de uma spec na régua.
pub const SAME: &str = "same";
/// O jar não escreveu o módulo (erro de parse): a spec fica fora do denominador.
pub const NO_ORACLE_MODULE: &str = "oraculo-sem-modulo";
/// O port ainda não tem gerador (cardtask CD-TLARS-010-T12).
#[cfg(test)]
pub const NO_GENERATOR: &str = "sem-gerador";

/// O que o jar deixou numa spec.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Oracle {
    pub exit: i32,
    pub has_module: bool,
    /// Vazio quando o jar escreveu o módulo.
    pub cause: String,
}

/// Se o jar escreveu o módulo: a linha `New file <nome> written.` é a evidência. O texto do
/// arquivo não serve — o corpus tem specs que já trazem um bloco `BEGIN TRANSLATION` antigo
/// (`CallGotoUnlabeledTest.tla`), e o jar não as reescreve quando o parse falha.
pub fn wrote_module(output: &str, tla: &str) -> bool {
    let line = format!("New file {tla} written.");
    output.lines().any(|seen| seen.trim() == line)
}

/// Se o arquivo reescrito pelo jar é um módulo traduzido.
pub fn has_translation_block(rewritten: &str) -> bool {
    rewritten.contains(TRANSLATION_MARKER)
}

/// O conteúdo de `oraculo.txt`: um campo por linha.
pub fn oracle_text(oracle: &Oracle) -> String {
    format!(
        "exit={}\nmodulo={}\nmotivo={}\n",
        oracle.exit,
        if oracle.has_module { "sim" } else { "nao" },
        oracle.cause
    )
}

/// Lê `oraculo.txt`; `None` quando o arquivo não tem os campos que a régua precisa.
pub fn parse_oracle(text: &str) -> Option<Oracle> {
    let field = |name: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(name))
            .map(str::to_string)
    };
    Some(Oracle {
        exit: field("exit=")?.parse().ok()?,
        has_module: field("modulo=")? == "sim",
        cause: field("motivo=").unwrap_or_default(),
    })
}

/// O motivo curto de uma execução do jar que não escreveu o módulo: a mensagem do bloco
/// `Unrecoverable error:` sem a posição, ou o término quando não houve bloco.
pub fn cause_of(output: &str, exit: i32) -> String {
    let Some(rest) = output.split("Unrecoverable error:").nth(1) else {
        return format!("o jar terminou com {exit} sem escrever o módulo");
    };
    let message: Vec<&str> = rest
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let joined = message.join(" ");
    let head = joined.trim_start_matches("-- ").trim();
    let without_position = match head.find(" line ") {
        Some(at) => &head[..at],
        None => head,
    };
    let cause = without_position
        .trim()
        .trim_end_matches('.')
        .trim_end_matches(" at")
        .trim();
    if cause.is_empty() {
        "o jar não escreveu o módulo".to_string()
    } else {
        cause.to_string()
    }
}

/// O resumo da régua: quantas iguais, sobre quantas comparáveis e as classes de falha.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub same: usize,
    pub total: usize,
    pub comparable: usize,
    pub oracle_skipped: usize,
    /// Classe e contagem, da mais frequente para a menos frequente.
    pub classes: Vec<(String, usize)>,
}

/// Resume o mapa `id -> status`. Só `oraculo-sem-modulo` sai do denominador.
pub fn summarize(status: &BTreeMap<String, String>, oracle_skipped: usize) -> Summary {
    let total = status.len();
    let same = status.values().filter(|value| *value == SAME).count();
    let comparable = total.saturating_sub(oracle_skipped);
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for value in status
        .values()
        .filter(|value| *value != SAME && *value != NO_ORACLE_MODULE)
    {
        *counts.entry(value.as_str()).or_default() += 1;
    }
    let mut classes: Vec<(String, usize)> = counts
        .into_iter()
        .map(|(class, count)| (class.to_string(), count))
        .collect();
    classes.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    Summary {
        same,
        total,
        comparable,
        oracle_skipped,
        classes,
    }
}

/// O piso: `id` e status, em ordem, com cabeçalho.
pub fn baseline_text(status: &BTreeMap<String, String>) -> String {
    let mut text = String::from("id\tstatus\n");
    for (id, value) in status {
        text.push_str(&format!("{id}\t{value}\n"));
    }
    text
}

/// As specs que eram `same` e deixaram de ser.
pub fn regressions(
    previous: &BTreeMap<String, String>,
    now: &BTreeMap<String, String>,
) -> Vec<String> {
    previous
        .iter()
        .filter(|(id, value)| {
            value.as_str() == SAME && now.get(*id).map(String::as_str) != Some(SAME)
        })
        .map(|(id, _)| id.clone())
        .collect()
}

/// A primeira linha em que o módulo do port e o do golden divergem.
pub fn first_difference(actual: &str, expected: &str) -> String {
    let ours: Vec<&str> = actual.split('\n').collect();
    let theirs: Vec<&str> = expected.split('\n').collect();
    for index in 0..ours.len().max(theirs.len()) {
        let left = ours.get(index).copied().unwrap_or("<fim>");
        let right = theirs.get(index).copied().unwrap_or("<fim>");
        if left != right {
            return format!("linha {}: port {:?} / golden {:?}", index + 1, left, right);
        }
    }
    "sem diferença de linha (só o tamanho)".to_string()
}

/// O `README.md` do golden: o comando medido, o hash do jar e a divisão por classe.
pub fn readme_text(total: usize, with_module: usize, jar: &Path, sha256: &str) -> String {
    format!(
        "# golden/pcal-gen\n\n\
         O módulo TLA+ que o `pcal.trans` do jar pinado escreve, por spec do corpus.\n\n\
         Comando, por spec, num sandbox novo com os `.tla` irmãos: o `pcal.trans` reescreve o\n\
         arquivo de entrada e deixa `<spec>.old`, então nem o `.old` nem o `.cfg` entram no\n\
         golden.\n\n\
         ```sh\n\
         java -cp <jar> pcal.trans -nocfg <spec>.tla\n\
         ```\n\n\
         Cada pasta é o id da spec com `/` trocado por `__` (o slug de `golden/pcal`) e tem:\n\n\
         - `<Modulo>.tla`: o arquivo como o jar o deixou, com o bloco de tradução;\n\
         - `saida.txt`: as linhas que o `pcal.trans` imprimiu;\n\
         - `oraculo.txt`: o término, se o jar escreveu o módulo e, quando não escreveu, o motivo.\n\n\
         O banner do módulo tem espaço no fim da linha e a linha do bloco traz o hash do código\n\
         PCal (`the hash of the PCal code: PCal-<32 hex>`): nenhuma normalização de espaço, a\n\
         comparação com `cargo xtask pcal-gen` é byte a byte.\n\n\
         jar: {}\n\nsha256: {sha256}\n\n\
         specs: {total} ({with_module} com módulo, {} sem módulo)\n",
        jar.display(),
        total - with_module
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(id, value)| (id.to_string(), value.to_string()))
            .collect()
    }

    #[test]
    fn the_jar_says_when_it_wrote_the_module_and_the_text_cannot_be_trusted() {
        let output = "pcal.trans Version 1.11 of 31 December 2020\nParsing completed.\nTranslation completed.\nNew file Euclid.tla written.\n";
        assert!(wrote_module(output, "Euclid.tla"));
        assert!(!wrote_module(output, "Outro.tla"));
        assert!(!wrote_module(
            "pcal.trans Version 1.11 of 31 December 2020\n\nUnrecoverable error:\n -- x\n",
            "Euclid.tla"
        ));
        // A spec do corpus que já traz um bloco antigo: há bloco, mas o jar não escreveu nada.
        assert!(has_translation_block("\\* BEGIN TRANSLATION - the hash"));
        assert!(!wrote_module("", "CallGotoUnlabeledTest.tla"));
    }

    #[test]
    fn an_oracle_record_round_trips() {
        let oracle = Oracle {
            exit: 0,
            has_module: true,
            cause: String::new(),
        };
        assert_eq!(parse_oracle(&oracle_text(&oracle)), Some(oracle));
        assert_eq!(parse_oracle("exit=0\n"), None);
    }

    #[test]
    fn a_parse_error_becomes_a_short_cause_without_the_position() {
        let output = "pcal.trans Version 1.11 of 31 December 2020\n\nUnrecoverable error:\n -- Expected \":=\" but found \"skip\"\n    line 5, column 7.\n\n";
        assert_eq!(cause_of(output, 255), "Expected \":=\" but found \"skip\"");
        let wrapped = "\nUnrecoverable error:\n -- Missing body of with statement\n    at line 5, column 5.\n\n";
        assert_eq!(cause_of(wrapped, 255), "Missing body of with statement");
        assert_eq!(
            cause_of("nada\n", 137),
            "o jar terminou com 137 sem escrever o módulo"
        );
    }

    #[test]
    fn only_the_specs_without_an_oracle_module_leave_the_denominator() {
        let status = status(&[
            ("a", SAME),
            ("b", NO_GENERATOR),
            ("c", NO_GENERATOR),
            ("d", NO_ORACLE_MODULE),
        ]);
        let summary = summarize(&status, 1);
        assert_eq!(summary.same, 1);
        assert_eq!(summary.total, 4);
        assert_eq!(summary.comparable, 3);
        assert_eq!(summary.classes, vec![(NO_GENERATOR.to_string(), 2)]);
    }

    #[test]
    fn a_piso_only_complains_about_specs_that_were_equal() {
        let previous = status(&[("a", SAME), ("b", NO_GENERATOR)]);
        let now = status(&[("a", "difere"), ("b", "sem-arquivo")]);
        assert_eq!(regressions(&previous, &now), vec!["a".to_string()]);
        assert!(regressions(&status(&[("b", NO_GENERATOR)]), &now).is_empty());
    }

    #[test]
    fn the_first_difference_names_the_line_and_both_sides() {
        assert_eq!(
            first_difference("a\nb", "a\nb"),
            "sem diferença de linha (só o tamanho)"
        );
        assert!(first_difference("a\nc", "a\nb").starts_with("linha 2: port \"c\" / golden \"b\""));
        assert!(first_difference("a", "a\nb").starts_with("linha 2: port \"<fim>\""));
    }

    #[test]
    fn the_baseline_has_a_header_and_one_line_per_spec() {
        let text = baseline_text(&status(&[("b", NO_GENERATOR), ("a", SAME)]));
        assert_eq!(text, "id\tstatus\na\tsame\nb\tsem-gerador\n");
    }
}
