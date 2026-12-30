use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use crate::witness_port::{Clause, Literal};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProofFormat {
    Lrat,
    Drat,
    Json,
}

impl ProofFormat {
    pub fn from_path(path: &Path) -> Self {
        match path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_ascii_lowercase())
            .as_deref()
        {
            Some("lrat") => ProofFormat::Lrat,
            Some("drat") => ProofFormat::Drat,
            _ => ProofFormat::Json,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofStep {
    pub id: u64,
    pub clause: Vec<Literal>,
    pub hints: Vec<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SatProofCert {
    pub label: String,
    pub cnf: Vec<Clause>,
    pub steps: Vec<ProofStep>,
}

fn is_tautology(clause: &[Literal]) -> bool {
    let mut seen: BTreeMap<u32, bool> = BTreeMap::new();
    for lit in clause {
        if let Some(&prev) = seen.get(&lit.var) {
            if prev != lit.positive {
                return true;
            }
        } else {
            seen.insert(lit.var, lit.positive);
        }
    }
    false
}

fn eval_clause(clause: &[Literal], assign: &BTreeMap<u32, bool>) -> (bool, Option<Literal>, bool) {
    let mut unassigned: Option<Literal> = None;
    for &lit in clause {
        match assign.get(&lit.var).copied() {
            Some(val) if val == lit.positive => return (true, None, false),
            Some(_) => {}
            None => match unassigned {
                None => unassigned = Some(lit),
                Some(prev) if prev == lit => {}
                Some(_) => return (false, None, true),
            },
        }
    }
    (false, unassigned, false)
}

pub fn verify_lrat(cnf: &[Clause], steps: &[ProofStep]) -> Result<(), String> {
    let mut db: BTreeMap<u64, Vec<Literal>> = BTreeMap::new();
    for (idx, clause) in cnf.iter().enumerate() {
        db.insert((idx as u64) + 1, clause.0.clone());
    }
    let mut derived_empty = false;
    for step in steps {
        if step.id == 0 {
            return Err("LRAT step id must be >= 1".to_string());
        }
        if db.contains_key(&step.id) {
            return Err(format!("LRAT duplicate clause id {}", step.id));
        }
        if derived_empty {
            return Err("LRAT proof contains steps after empty clause".to_string());
        }
        if is_tautology(&step.clause) {
            return Err(format!("LRAT step {} adds a tautological clause", step.id));
        }
        if step.hints.is_empty() {
            return Err(format!("LRAT step {} has no hints", step.id));
        }
        let mut assign: BTreeMap<u32, bool> = BTreeMap::new();
        for &lit in &step.clause {
            assign.insert(lit.var, !lit.positive);
        }
        let last_idx = step.hints.len() - 1;
        for (h_idx, &hid) in step.hints.iter().enumerate() {
            let hint_clause = db
                .get(&hid)
                .ok_or_else(|| format!("LRAT step {} cites missing hint {hid}", step.id))?;
            let (satisfied, unit_lit, multiple) = eval_clause(hint_clause, &assign);
            if h_idx < last_idx {
                if satisfied {
                    return Err(format!(
                        "LRAT step {} unit hint {hid} is already satisfied",
                        step.id
                    ));
                }
                if multiple {
                    return Err(format!("LRAT step {} hint {hid} is not unit", step.id));
                }
                let Some(u) = unit_lit else {
                    return Err(format!(
                        "LRAT step {} non-final hint {hid} is already falsified",
                        step.id
                    ));
                };
                assign.insert(u.var, u.positive);
            } else {
                if satisfied {
                    return Err(format!(
                        "LRAT step {} conflict hint {hid} is already satisfied",
                        step.id
                    ));
                }
                if multiple || unit_lit.is_some() {
                    return Err(format!(
                        "LRAT step {} final hint {hid} is not a conflict",
                        step.id
                    ));
                }
            }
        }
        if step.clause.is_empty() {
            derived_empty = true;
        }
        db.insert(step.id, step.clause.clone());
    }
    if !derived_empty {
        return Err("LRAT proof does not derive the empty clause".to_string());
    }
    Ok(())
}

pub fn verify_drat(cnf: &[Clause], steps: &[ProofStep]) -> Result<(), String> {
    let mut db: Vec<Vec<Literal>> = cnf.iter().map(|c| c.0.clone()).collect();
    let mut derived_empty = false;
    for step in steps {
        if derived_empty {
            return Err("DRAT proof contains steps after empty clause".to_string());
        }
        if is_tautology(&step.clause) {
            return Err(format!("DRAT step {} adds a tautological clause", step.id));
        }
        let mut assign: BTreeMap<u32, bool> = BTreeMap::new();
        for &lit in &step.clause {
            assign.insert(lit.var, !lit.positive);
        }
        let mut conflict = false;
        loop {
            let mut propagated = false;
            for clause in &db {
                let (satisfied, unit_lit, multiple) = eval_clause(clause, &assign);
                if satisfied {
                    continue;
                }
                if !multiple {
                    match unit_lit {
                        None => {
                            conflict = true;
                            break;
                        }
                        Some(u) => {
                            assign.insert(u.var, u.positive);
                            propagated = true;
                        }
                    }
                }
            }
            if conflict || !propagated {
                break;
            }
        }
        if !conflict {
            return Err(format!("DRAT step {} failed RUP verification", step.id));
        }
        if step.clause.is_empty() {
            derived_empty = true;
        }
        db.push(step.clause.clone());
    }
    if !derived_empty {
        return Err("DRAT proof does not derive the empty clause".to_string());
    }
    Ok(())
}

fn format_lit(lit: Literal) -> i64 {
    if lit.positive {
        i64::from(lit.var)
    } else {
        -i64::from(lit.var)
    }
}

pub fn format_dimacs_cnf(cnf: &[Clause]) -> String {
    let mut max_var: u32 = 0;
    for clause in cnf {
        for lit in &clause.0 {
            if lit.var > max_var {
                max_var = lit.var;
            }
        }
    }
    let mut out = String::new();
    let _ = writeln!(out, "p cnf {max_var} {}", cnf.len());
    for clause in cnf {
        for &lit in &clause.0 {
            let _ = write!(out, "{} ", format_lit(lit));
        }
        out.push_str("0\n");
    }
    out
}

pub fn format_lrat(steps: &[ProofStep]) -> String {
    let mut out = String::new();
    for step in steps {
        let _ = write!(out, "{}", step.id);
        for &lit in &step.clause {
            let _ = write!(out, " {}", format_lit(lit));
        }
        out.push_str(" 0");
        for &hid in &step.hints {
            let _ = write!(out, " {hid}");
        }
        out.push_str(" 0\n");
    }
    out
}

pub fn format_drat(steps: &[ProofStep]) -> String {
    let mut out = String::new();
    for step in steps {
        for &lit in &step.clause {
            let _ = write!(out, "{} ", format_lit(lit));
        }
        out.push_str("0\n");
    }
    out
}

pub fn json_escape_str(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

pub fn format_sat_cert_json(cert: &SatProofCert) -> String {
    let cnf_str = format_dimacs_cnf(&cert.cnf);
    let lrat_str = format_lrat(&cert.steps);
    let drat_str = format_drat(&cert.steps);
    let vars: BTreeSet<u32> = cert
        .cnf
        .iter()
        .flat_map(|c| c.0.iter().map(|l| l.var))
        .collect();
    format!(
        "{{\"label\":\"{}\",\"vars\":{},\"clauses\":{},\"steps\":{},\"dimacs_cnf\":\"{}\",\"lrat\":\"{}\",\"drat\":\"{}\"}}",
        json_escape_str(&cert.label),
        vars.len(),
        cert.cnf.len(),
        cert.steps.len(),
        json_escape_str(&cnf_str),
        json_escape_str(&lrat_str),
        json_escape_str(&drat_str)
    )
}

pub fn format_sat_certs_json(certs: &[SatProofCert]) -> String {
    let items: Vec<String> = certs.iter().map(format_sat_cert_json).collect();
    format!(
        "{{\"schema\":\"tlcrs.proof_cert.v1\",\"kind\":\"sat\",\"verified\":true,\"sat_certs\":[{}]}}\n",
        items.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_unsat() -> (Vec<Clause>, Vec<ProofStep>) {
        let cnf = vec![
            Clause(vec![Literal::pos(1), Literal::pos(2)]),
            Clause(vec![Literal::neg(1), Literal::pos(2)]),
            Clause(vec![Literal::pos(1), Literal::neg(2)]),
            Clause(vec![Literal::neg(1), Literal::neg(2)]),
        ];
        let steps = vec![
            ProofStep {
                id: 5,
                clause: vec![Literal::pos(2)],
                hints: vec![1, 2],
            },
            ProofStep {
                id: 6,
                clause: vec![],
                hints: vec![5, 3, 4],
            },
        ];
        (cnf, steps)
    }

    #[test]
    fn verifies_valid_lrat_and_drat_proofs() {
        let (cnf, steps) = sample_unsat();
        assert_eq!(verify_lrat(&cnf, &steps), Ok(()));
        assert_eq!(verify_drat(&cnf, &steps), Ok(()));
    }

    #[test]
    fn handles_duplicate_literals_in_original_clause() {
        let cnf = vec![
            Clause(vec![Literal::pos(1), Literal::pos(1)]),
            Clause(vec![Literal::neg(1)]),
        ];
        let steps = vec![ProofStep {
            id: 3,
            clause: vec![],
            hints: vec![1, 2],
        }];
        assert_eq!(verify_lrat(&cnf, &steps), Ok(()));
        assert_eq!(verify_drat(&cnf, &steps), Ok(()));
    }

    #[test]
    fn rejects_tampered_lrat_proofs() {
        let (cnf, steps) = sample_unsat();

        let mut missing_hint = steps.clone();
        missing_hint[1].hints = vec![5, 99, 4];
        assert!(verify_lrat(&cnf, &missing_hint).is_err());

        let mut non_unit = steps.clone();
        non_unit[0].hints = vec![1, 3];
        assert!(verify_lrat(&cnf, &non_unit).is_err());

        let mut dup_id = steps.clone();
        dup_id[1].id = 5;
        assert!(verify_lrat(&cnf, &dup_id).is_err());

        let mut wrong_lit = steps.clone();
        wrong_lit[0].clause = vec![Literal::neg(2)];
        assert!(verify_lrat(&cnf, &wrong_lit).is_err());

        let sat_cnf = vec![
            Clause(vec![Literal::pos(1), Literal::pos(2)]),
            Clause(vec![Literal::neg(1), Literal::neg(2)]),
        ];
        assert!(verify_drat(&sat_cnf, &wrong_lit).is_err());

        let truncated = vec![steps[0].clone()];
        assert!(verify_lrat(&cnf, &truncated).is_err());
        assert!(verify_drat(&cnf, &truncated).is_err());
    }
}
