use std::collections::BTreeSet;

use crate::proof_cert::{verify_lrat, ProofStep, SatProofCert};
use crate::witness_port::{CertifiedSatVerdict, Clause, Literal};

#[derive(Debug, Clone)]
pub(crate) struct Level0Reason {
    pub(crate) cid: u64,
    pub(crate) vars: Vec<usize>,
}

pub(crate) enum PreprocessResult {
    Early(CertifiedSatVerdict),
    Ready {
        vars: Vec<u32>,
        units: Vec<(u64, usize)>,
        multi: Vec<(u64, Vec<usize>)>,
        early_empty: Option<u64>,
    },
}

pub(crate) fn preprocess_clauses(clauses: &[Clause]) -> PreprocessResult {
    if clauses.is_empty() {
        return PreprocessResult::Early(CertifiedSatVerdict::Sat(Vec::new()));
    }
    let mut vars = Vec::new();
    let mut empty_cid: Option<u64> = None;
    for (idx, clause) in clauses.iter().enumerate() {
        if clause.0.is_empty() && empty_cid.is_none() {
            empty_cid = Some((idx as u64) + 1);
        }
        for lit in &clause.0 {
            if lit.var == 0 {
                return PreprocessResult::Early(CertifiedSatVerdict::Unknown(
                    "literal variable index must be >= 1".to_string(),
                ));
            }
            vars.push(lit.var);
        }
    }
    if let Some(cid) = empty_cid {
        let cert = SatProofCert {
            label: "cdcl".to_string(),
            cnf: clauses.to_vec(),
            steps: vec![ProofStep {
                id: (clauses.len() as u64) + 1,
                clause: Vec::new(),
                hints: vec![cid],
            }],
        };
        return PreprocessResult::Early(finalize_cert(clauses, cert));
    }
    vars.sort_unstable();
    vars.dedup();
    if vars.is_empty() {
        return PreprocessResult::Early(CertifiedSatVerdict::Sat(Vec::new()));
    }
    let mut units = Vec::new();
    let mut multi = Vec::new();
    let mut early_empty = None;
    for (idx, clause) in clauses.iter().enumerate() {
        let orig_cid = (idx as u64) + 1;
        let mut lits = Vec::with_capacity(clause.0.len());
        for lit in &clause.0 {
            let vidx = vars.binary_search(&lit.var).expect("collected var");
            lits.push((vidx << 1) | usize::from(!lit.positive));
        }
        lits.sort_unstable();
        lits.dedup();
        if lits
            .windows(2)
            .any(|pair| (pair[0] & !1) == (pair[1] & !1) && pair[0] != pair[1])
        {
            continue;
        }
        match lits.len() {
            0 => {
                early_empty = Some(orig_cid);
                break;
            }
            1 => units.push((orig_cid, lits[0])),
            _ => multi.push((orig_cid, lits)),
        }
    }
    PreprocessResult::Ready {
        vars,
        units,
        multi,
        early_empty,
    }
}

pub(crate) fn finalize_cert(clauses: &[Clause], cert: SatProofCert) -> CertifiedSatVerdict {
    match verify_lrat(clauses, &cert.steps) {
        Ok(()) => CertifiedSatVerdict::Unsat(cert),
        Err(err) => CertifiedSatVerdict::Unknown(format!("LRAT verification failed: {err}")),
    }
}

pub(crate) fn verify_model(clauses: &[Clause], model: &[Literal]) -> bool {
    clauses.iter().all(|clause| {
        clause.0.iter().any(|lit| {
            model
                .binary_search_by_key(&lit.var, |entry| entry.var)
                .ok()
                .map(|idx| model[idx].positive == lit.positive)
                .unwrap_or(false)
        })
    })
}

pub(crate) fn luby(mut x: usize) -> usize {
    let mut size = 1usize;
    let mut seq = 0usize;
    let target = x.saturating_add(1);
    while size < target {
        seq += 1;
        size = size.saturating_mul(2).saturating_add(1);
    }
    while size.saturating_sub(1) != x {
        size = (size.saturating_sub(1)) >> 1;
        if size == 0 {
            return 1;
        }
        seq = seq.saturating_sub(1);
        x %= size;
    }
    1usize.checked_shl(seq as u32).unwrap_or(usize::MAX)
}

pub(crate) fn decode_clause_lits(lits: &[usize], vars: &[u32]) -> Vec<Literal> {
    lits.iter()
        .map(|&code| {
            let var = vars[code >> 1];
            let positive = (code & 1) == 0;
            Literal { var, positive }
        })
        .collect()
}

pub(crate) fn collect_level0_hints(
    seed_vars: &[usize],
    level0_reason: &[Option<Level0Reason>],
    trail_pos: &[Option<usize>],
) -> Vec<u64> {
    let mut visited = BTreeSet::new();
    let mut stack: Vec<usize> = seed_vars.to_vec();
    let mut ordered: Vec<(usize, u64)> = Vec::new();
    while let Some(var) = stack.pop() {
        if !visited.insert(var) {
            continue;
        }
        let Some(reason) = level0_reason.get(var).and_then(|r| r.as_ref()) else {
            continue;
        };
        let pos = trail_pos.get(var).and_then(|p| *p).unwrap_or(usize::MAX);
        ordered.push((pos, reason.cid));
        for &dep in &reason.vars {
            if dep != var && !visited.contains(&dep) {
                stack.push(dep);
            }
        }
    }
    ordered.sort_by_key(|&(pos, cid)| (pos, cid));
    let mut out = Vec::with_capacity(ordered.len());
    let mut seen_cids = BTreeSet::new();
    for (_, cid) in ordered {
        if seen_cids.insert(cid) {
            out.push(cid);
        }
    }
    out
}

pub(crate) fn build_learnt_hints(
    level0_seed_vars: &[usize],
    resolved_cids: &[u64],
    conflict_cid: u64,
    level0_reason: &[Option<Level0Reason>],
    trail_pos: &[Option<usize>],
) -> Vec<u64> {
    let mut hints = collect_level0_hints(level0_seed_vars, level0_reason, trail_pos);
    let mut seen: BTreeSet<u64> = hints.iter().copied().collect();
    for &cid in resolved_cids.iter().rev() {
        if seen.insert(cid) {
            hints.push(cid);
        }
    }
    if seen.insert(conflict_cid) {
        hints.push(conflict_cid);
    }
    hints
}

pub(crate) fn build_empty_hints(
    conflict_vars: &[usize],
    conflict_cid: u64,
    level0_reason: &[Option<Level0Reason>],
    trail_pos: &[Option<usize>],
) -> Vec<u64> {
    let mut hints = collect_level0_hints(conflict_vars, level0_reason, trail_pos);
    if !hints.contains(&conflict_cid) {
        hints.push(conflict_cid);
    }
    hints
}
