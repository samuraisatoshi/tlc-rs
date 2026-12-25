use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::app::dump_check::{DumpReport, Outcome};
use crate::domain::errors::{Result, XtaskError};

pub(super) fn load(path: &Path) -> Result<BTreeMap<String, String>> {
    let text = fs::read_to_string(path)
        .map_err(|e| XtaskError::io(format!("lendo {}", path.display()), e))?;
    let mut map = BTreeMap::new();
    for line in text.lines().skip(1) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut cols = line.split('\t');
        let (Some(id), Some(sha256)) = (cols.next(), cols.next()) else {
            return Err(XtaskError::Corpus(format!(
                "invalid known-ledger line in {}: {line:?}",
                path.display()
            )));
        };
        map.insert(id.to_string(), sha256.to_string());
    }
    Ok(map)
}

pub(super) fn verify_pairs(
    equal: &[String],
    diffs: &[(String, String)],
    ledger_path: &Path,
) -> Result<(usize, Vec<String>)> {
    let known = load(ledger_path)?;
    let mut problems = Vec::new();
    let mut matched = 0usize;
    for id in equal {
        if known.contains_key(id) {
            problems.push(format!("stale known entry: {id}"));
        }
    }
    for (id, actual) in diffs {
        match known.get(id) {
            Some(expected) if expected == actual => matched += 1,
            Some(expected) => problems.push(format!(
                "changed known entry {id}: expected {expected} got {actual}"
            )),
            None => problems.push(format!("new diff {id}: {actual}")),
        }
    }
    Ok((matched, problems))
}

pub(super) fn verify_dump_report(
    report: &DumpReport,
    ledger_path: &Path,
) -> Result<(usize, Vec<String>)> {
    let mut equal = Vec::new();
    let mut diffs = Vec::new();
    let mut problems = Vec::new();
    for row in &report.rows {
        match &row.outcome {
            Outcome::Equal => equal.push(row.id.clone()),
            Outcome::HashDiffers { actual, .. } => diffs.push((row.id.clone(), actual.clone())),
            Outcome::Excluded(_) => {}
            other => problems.push(format!("unexpected outcome {}: {:?}", row.id, other)),
        }
    }
    let (matched, mut ledger_problems) = verify_pairs(&equal, &diffs, ledger_path)?;
    problems.append(&mut ledger_problems);
    Ok((matched, problems))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_pairs_catches_changed_new_and_stale_entries() {
        let dir = crate::infra::scratch_dir("known-ledger-test");
        let ledger = dir.join("known.tsv");
        fs::write(&ledger, "id\tsha256\treason\nA\taaa\tr1\nB\tbbb\tr2\n").unwrap();

        let (matched, problems) = verify_pairs(
            &["C".to_string()],
            &[
                ("A".to_string(), "aaa".to_string()),
                ("B".to_string(), "bbb".to_string()),
            ],
            &ledger,
        )
        .unwrap();
        assert_eq!(matched, 2);
        assert!(problems.is_empty());

        let (_, changed) = verify_pairs(
            &[],
            &[
                ("A".to_string(), "xxx".to_string()),
                ("B".to_string(), "bbb".to_string()),
                ("D".to_string(), "ddd".to_string()),
            ],
            &ledger,
        )
        .unwrap();
        assert!(changed.iter().any(|p| p.contains("changed known entry A")));
        assert!(changed.iter().any(|p| p.contains("new diff D")));

        let (_, stale) = verify_pairs(
            &["A".to_string()],
            &[("B".to_string(), "bbb".to_string())],
            &ledger,
        )
        .unwrap();
        assert!(stale.iter().any(|p| p.contains("stale known entry: A")));
    }
}
