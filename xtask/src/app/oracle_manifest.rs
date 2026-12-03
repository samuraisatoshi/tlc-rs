//! Manifesto compacto de uma rodada do oráculo e comparação sem reabrir as saídas completas.

use std::collections::{BTreeMap, BTreeSet};

use crate::domain::cli_census::canonical_text;
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::TextDigest;
use crate::domain::run::RunRecord;
use crate::domain::verdict::{classify_for, has_periodic_liveness_check};

pub const HEADER: &str = "id\tlines\tsha256\tverdict\texit_code\tverdict_only";
pub type Manifest = BTreeMap<String, ManifestRow>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestRow {
    pub lines: usize,
    pub sha256: String,
    pub verdict: String,
    pub exit_code: String,
    pub verdict_only: bool,
}

pub fn row_for(
    text: &str,
    record: &RunRecord,
    periodic_liveness: bool,
    digest: &dyn TextDigest,
) -> ManifestRow {
    ManifestRow {
        lines: text.lines().count(),
        sha256: digest.sha256_hex_of_text(text),
        verdict: classify_for(record.tool, &record.status, &record.stdout)
            .label()
            .to_string(),
        exit_code: record
            .status
            .exit_code()
            .map(|code| code.to_string())
            .unwrap_or_else(|| record.status.label()),
        verdict_only: periodic_liveness,
    }
}

pub fn from_records(records: &[RunRecord], digest: &dyn TextDigest) -> Result<Manifest> {
    if records.is_empty() {
        return Err(XtaskError::Corpus(
            "a rodada não tem nenhuma execução gravada".to_string(),
        ));
    }
    let mut by_id: BTreeMap<&str, Vec<&RunRecord>> = BTreeMap::new();
    for record in records {
        by_id.entry(record.id.as_str()).or_default().push(record);
    }
    let mut rows = BTreeMap::new();
    for (id, mut attempts) in by_id {
        attempts.sort_by_key(|record| record.attempt);
        let first = attempts[0];
        let text = canonical_text(
            &first.status,
            &first.stdout,
            &first.stderr,
            &first.sandbox_dir,
        );
        let periodic = attempts
            .iter()
            .any(|record| has_periodic_liveness_check(&record.stdout));
        rows.insert(id.to_string(), row_for(&text, first, periodic, digest));
    }
    Ok(rows)
}

pub fn render(rows: &Manifest) -> String {
    let mut text = format!("{HEADER}\n");
    for (id, row) in rows {
        text.push_str(&row_line(id, row));
    }
    text
}

pub fn row_line(id: &str, row: &ManifestRow) -> String {
    format!(
        "{id}\t{}\t{}\t{}\t{}\t{}\n",
        row.lines,
        row.sha256,
        row.verdict,
        row.exit_code,
        if row.verdict_only { 1 } else { 0 }
    )
}

pub fn parse_manifest(text: &str) -> Result<Manifest> {
    let mut rows = BTreeMap::new();
    for (index, line) in text.lines().enumerate().skip(1) {
        if line.is_empty() {
            continue;
        }
        let columns: Vec<&str> = line.split('\t').collect();
        let [id, lines, sha256, rest @ ..] = columns.as_slice() else {
            return Err(invalid_row(index, line));
        };
        let (verdict, exit_code, verdict_only) = match rest {
            [] => (String::new(), String::new(), false),
            [verdict, exit_code, flag] => (
                verdict.to_string(),
                exit_code.to_string(),
                parse_flag(index, line, flag)?,
            ),
            _ => return Err(invalid_row(index, line)),
        };
        let lines = lines
            .parse()
            .map_err(|_| XtaskError::Corpus(format!("número de linhas inválido em {line:?}")))?;
        let row = ManifestRow {
            lines,
            sha256: sha256.to_string(),
            verdict,
            exit_code,
            verdict_only,
        };
        if rows.insert(id.to_string(), row).is_some() {
            return Err(XtaskError::Corpus(format!(
                "manifesto: o id {id} aparece duas vezes"
            )));
        }
    }
    Ok(rows)
}

fn invalid_row(index: usize, line: &str) -> XtaskError {
    XtaskError::Corpus(format!(
        "manifesto: a linha {} não tem três ou seis colunas: {line:?}",
        index + 1
    ))
}

fn parse_flag(index: usize, line: &str, flag: &str) -> Result<bool> {
    match flag {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => Err(XtaskError::Corpus(format!(
            "manifesto: verdict_only inválido na linha {}: {line:?}",
            index + 1
        ))),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Divergence {
    pub id: String,
    pub field: String,
    pub expected: String,
    pub actual: String,
}

pub fn first_divergence(expected: &Manifest, actual: &Manifest) -> Option<Divergence> {
    let ids: BTreeSet<&str> = expected
        .keys()
        .chain(actual.keys())
        .map(String::as_str)
        .collect();
    for id in ids {
        let (Some(expected_row), Some(actual_row)) = (expected.get(id), actual.get(id)) else {
            return Some(Divergence {
                id: id.to_string(),
                field: "id".to_string(),
                expected: if expected.contains_key(id) {
                    "presente".to_string()
                } else {
                    "ausente".to_string()
                },
                actual: if actual.contains_key(id) {
                    "presente".to_string()
                } else {
                    "ausente".to_string()
                },
            });
        };
        for (field, expected_value, actual_value) in [
            ("verdict", &expected_row.verdict, &actual_row.verdict),
            ("exit_code", &expected_row.exit_code, &actual_row.exit_code),
        ] {
            if expected_value != actual_value {
                return Some(difference(id, field, expected_value, actual_value));
            }
        }
        if !expected_row.verdict_only {
            if expected_row.lines != actual_row.lines {
                return Some(difference(
                    id,
                    "lines",
                    &expected_row.lines.to_string(),
                    &actual_row.lines.to_string(),
                ));
            }
            if expected_row.sha256 != actual_row.sha256 {
                return Some(difference(
                    id,
                    "sha256",
                    &expected_row.sha256,
                    &actual_row.sha256,
                ));
            }
        }
    }
    None
}

fn difference(id: &str, field: &str, expected: &str, actual: &str) -> Divergence {
    Divergence {
        id: id.to_string(),
        field: field.to_string(),
        expected: expected.to_string(),
        actual: actual.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(sha256: &str) -> ManifestRow {
        ManifestRow {
            lines: 1,
            sha256: sha256.to_string(),
            verdict: "success".to_string(),
            exit_code: "0".to_string(),
            verdict_only: false,
        }
    }

    #[test]
    fn old_and_new_rows_parse_with_the_same_prefix() {
        let old = parse_manifest("id\tlines\tsha256\nA\t3\tabc\n").expect("v1");
        assert_eq!(old["A"].lines, 3);
        assert_eq!(old["A"].sha256, "abc");
        assert!(old["A"].verdict.is_empty() && !old["A"].verdict_only);

        let new = parse_manifest(
            "id\tlines\tsha256\tverdict\texit_code\tverdict_only\nA\t3\tabc\tsuccess\t0\t1\n",
        )
        .expect("v2");
        assert_eq!(new["A"].verdict, "success");
        assert_eq!(new["A"].exit_code, "0");
        assert!(new["A"].verdict_only);
        assert_eq!(&new["A"].sha256, &old["A"].sha256);
    }

    #[test]
    fn verdict_only_ignores_sha_but_not_verdict_or_exit_code() {
        let mut expected = BTreeMap::from([("A".to_string(), row("old"))]);
        expected.get_mut("A").expect("linha").verdict_only = true;
        let actual = BTreeMap::from([("A".to_string(), row("new"))]);
        assert_eq!(first_divergence(&expected, &actual), None);

        let mut wrong = actual.clone();
        wrong.get_mut("A").expect("linha").exit_code = "12".to_string();
        let error = first_divergence(&expected, &wrong).expect("código diferente");
        assert_eq!(error.field, "exit_code");
        assert_eq!((error.expected, error.actual), ("0".into(), "12".into()));
    }

    #[test]
    fn an_ordinary_row_reports_a_sha_mismatch() {
        let expected = BTreeMap::from([("A".to_string(), row("old"))]);
        let actual = BTreeMap::from([("A".to_string(), row("new"))]);
        let error = first_divergence(&expected, &actual).expect("SHA diferente");
        assert_eq!(error.field, "sha256");
        assert_eq!((error.expected, error.actual), ("old".into(), "new".into()));
    }

    #[test]
    fn the_first_divergence_follows_id_order() {
        let expected = BTreeMap::from([
            ("A".to_string(), row("a")),
            ("B".to_string(), row("b")),
            ("C".to_string(), row("c")),
        ]);
        let mut actual = expected.clone();
        actual.get_mut("B").expect("B").sha256 = "B!".to_string();
        actual.get_mut("C").expect("C").exit_code = "9".to_string();
        assert_eq!(
            first_divergence(&expected, &actual)
                .expect("divergência")
                .id,
            "B"
        );
    }

    #[test]
    fn a_line_count_mismatch_is_reported_even_when_the_sha_matches() {
        let expected = BTreeMap::from([("A".to_string(), row("same"))]);
        let mut actual = BTreeMap::from([("A".to_string(), row("same"))]);
        actual.get_mut("A").expect("A").lines = 2;
        let error = first_divergence(&expected, &actual).expect("linhas diferentes");
        assert_eq!(error.field, "lines");
        assert_eq!((error.expected, error.actual), ("1".into(), "2".into()));
    }
}
