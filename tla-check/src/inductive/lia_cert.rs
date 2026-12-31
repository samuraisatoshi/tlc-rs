use std::collections::{BTreeMap, BTreeSet, VecDeque};

const MAX_LIA_VARS: usize = 12;
const MAX_LIA_CONSTRAINTS: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndLit {
    False,
    True,
    IntLe {
        coeffs: BTreeMap<String, i128>,
        bound: i128,
    },
    TermEq(String, String),
    TermNe(String, String),
    BoolIs(String, bool),
    BoolNot(String, bool),
    StrIs(String, String),
    StrNot(String, String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiaStep {
    DirectFalse {
        lit_idx: usize,
    },
    BoolConflict {
        a_idx: usize,
        b_idx: usize,
    },
    StrConflict {
        a_idx: usize,
        b_idx: usize,
    },
    CongruenceConflict {
        eq_chain: Vec<usize>,
        ne_idx: usize,
    },
    SeedInt {
        lit_idx: usize,
        out_idx: usize,
    },
    GcdTighten {
        in_idx: usize,
        divisor: i128,
        out_idx: usize,
    },
    FmCombine {
        a_idx: usize,
        b_idx: usize,
        m_a: i128,
        m_b: i128,
        out_idx: usize,
    },
    Contradiction {
        row_idx: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiaBranchCert {
    pub steps: Vec<LiaStep>,
}

#[derive(Debug, Clone)]
struct Row {
    coeffs: BTreeMap<String, i128>,
    bound: i128,
    id: usize,
}

fn gcd_i128(a: i128, b: i128) -> i128 {
    let mut x = a.unsigned_abs();
    let mut y = b.unsigned_abs();
    while y != 0 {
        let t = x % y;
        x = y;
        y = t;
    }
    i128::try_from(x).unwrap_or(0)
}

fn row_gcd(coeffs: &BTreeMap<String, i128>) -> i128 {
    let mut g = 0i128;
    for &c in coeffs.values() {
        g = gcd_i128(g, c);
        if g == 1 {
            return 1;
        }
    }
    g
}

fn combine_rows(
    a: &BTreeMap<String, i128>,
    ba: i128,
    ma: i128,
    b: &BTreeMap<String, i128>,
    mb: i128,
    mb_bound: i128,
) -> Option<(BTreeMap<String, i128>, i128)> {
    let mut coeffs = BTreeMap::new();
    for (k, &v) in a {
        let next = v.checked_mul(ma)?;
        if next != 0 {
            coeffs.insert(k.clone(), next);
        }
    }
    for (k, &v) in b {
        let scaled = v.checked_mul(mb)?;
        let next = coeffs.get(k).copied().unwrap_or(0).checked_add(scaled)?;
        if next == 0 {
            coeffs.remove(k);
        } else {
            coeffs.insert(k.clone(), next);
        }
    }
    let bound = ba.checked_mul(ma)?.checked_add(mb_bound.checked_mul(mb)?)?;
    Some((coeffs, bound))
}

pub fn prove_branch_unsat(branch: &[IndLit]) -> Option<LiaBranchCert> {
    for (idx, lit) in branch.iter().enumerate() {
        match lit {
            IndLit::False => {
                return verify_and_return(branch, vec![LiaStep::DirectFalse { lit_idx: idx }]);
            }
            IndLit::IntLe { coeffs, bound } if coeffs.is_empty() && *bound < 0 => {
                return verify_and_return(branch, vec![LiaStep::DirectFalse { lit_idx: idx }]);
            }
            _ => {}
        }
    }
    if let Some(cert) = prove_bool_conflict(branch) {
        return verify_and_return(branch, cert);
    }
    if let Some(cert) = prove_str_conflict(branch) {
        return verify_and_return(branch, cert);
    }
    if let Some(cert) = prove_congruence_conflict(branch) {
        return verify_and_return(branch, cert);
    }
    if let Some(cert) = prove_lia_fm(branch) {
        return verify_and_return(branch, cert);
    }
    None
}

fn verify_and_return(branch: &[IndLit], steps: Vec<LiaStep>) -> Option<LiaBranchCert> {
    let cert = LiaBranchCert { steps };
    verify_lia_cert(branch, &cert).ok()?;
    Some(cert)
}

fn prove_bool_conflict(branch: &[IndLit]) -> Option<Vec<LiaStep>> {
    for (i, li) in branch.iter().enumerate() {
        for (j, lj) in branch.iter().enumerate().skip(i + 1) {
            let clash = match (li, lj) {
                (IndLit::BoolIs(a, va), IndLit::BoolIs(b, vb)) => a == b && va != vb,
                (IndLit::BoolIs(a, va), IndLit::BoolNot(b, vb))
                | (IndLit::BoolNot(a, va), IndLit::BoolIs(b, vb)) => a == b && va == vb,
                _ => false,
            };
            if clash {
                return Some(vec![LiaStep::BoolConflict { a_idx: i, b_idx: j }]);
            }
        }
    }
    None
}

fn prove_str_conflict(branch: &[IndLit]) -> Option<Vec<LiaStep>> {
    for (i, li) in branch.iter().enumerate() {
        for (j, lj) in branch.iter().enumerate().skip(i + 1) {
            let clash = match (li, lj) {
                (IndLit::StrIs(a, va), IndLit::StrIs(b, vb)) => a == b && va != vb,
                (IndLit::StrIs(a, va), IndLit::StrNot(b, vb))
                | (IndLit::StrNot(a, va), IndLit::StrIs(b, vb)) => a == b && va == vb,
                _ => false,
            };
            if clash {
                return Some(vec![LiaStep::StrConflict { a_idx: i, b_idx: j }]);
            }
        }
    }
    None
}

fn prove_congruence_conflict(branch: &[IndLit]) -> Option<Vec<LiaStep>> {
    let mut adj: BTreeMap<&str, Vec<(&str, usize)>> = BTreeMap::new();
    for (idx, lit) in branch.iter().enumerate() {
        if let IndLit::TermEq(a, b) = lit {
            adj.entry(a.as_str()).or_default().push((b.as_str(), idx));
            adj.entry(b.as_str()).or_default().push((a.as_str(), idx));
        }
    }
    for (ne_idx, lit) in branch.iter().enumerate() {
        let IndLit::TermNe(src, dst) = lit else {
            continue;
        };
        if src == dst {
            return Some(vec![LiaStep::CongruenceConflict {
                eq_chain: Vec::new(),
                ne_idx,
            }]);
        }
        let mut visited: BTreeSet<&str> = BTreeSet::new();
        let mut parent: BTreeMap<&str, (&str, usize)> = BTreeMap::new();
        let mut queue = VecDeque::new();
        visited.insert(src.as_str());
        queue.push_back(src.as_str());
        let mut found = false;
        while let Some(cur) = queue.pop_front() {
            if cur == dst.as_str() {
                found = true;
                break;
            }
            if let Some(edges) = adj.get(cur) {
                for &(next, eidx) in edges {
                    if visited.insert(next) {
                        parent.insert(next, (cur, eidx));
                        queue.push_back(next);
                    }
                }
            }
        }
        if found {
            let mut chain = Vec::new();
            let mut cur = dst.as_str();
            while cur != src.as_str() {
                let &(prev, eidx) = parent.get(cur)?;
                chain.push(eidx);
                cur = prev;
            }
            chain.reverse();
            return Some(vec![LiaStep::CongruenceConflict {
                eq_chain: chain,
                ne_idx,
            }]);
        }
    }
    None
}

fn prove_lia_fm(branch: &[IndLit]) -> Option<Vec<LiaStep>> {
    let mut steps = Vec::new();
    let mut rows: Vec<Row> = Vec::new();
    let mut next_id = 0usize;
    let mut vars = BTreeSet::new();
    for (lit_idx, lit) in branch.iter().enumerate() {
        let IndLit::IntLe { coeffs, bound } = lit else {
            continue;
        };
        let mut clean = BTreeMap::new();
        for (k, &v) in coeffs {
            if v != 0 {
                vars.insert(k.clone());
                clean.insert(k.clone(), v);
            }
        }
        let id = next_id;
        next_id += 1;
        steps.push(LiaStep::SeedInt {
            lit_idx,
            out_idx: id,
        });
        let row = tighten_row(clean, *bound, id, &mut steps, &mut next_id)?;
        if row.coeffs.is_empty() && row.bound < 0 {
            steps.push(LiaStep::Contradiction { row_idx: row.id });
            return Some(steps);
        }
        rows.push(row);
    }
    if rows.is_empty() || vars.len() > MAX_LIA_VARS || rows.len() > MAX_LIA_CONSTRAINTS {
        return None;
    }
    for var in vars {
        let mut pos = Vec::new();
        let mut neg = Vec::new();
        let mut rest = Vec::new();
        for row in rows {
            match row.coeffs.get(&var).copied().unwrap_or(0) {
                c if c > 0 => pos.push((row, c)),
                c if c < 0 => neg.push((row, c)),
                _ => rest.push(row),
            }
        }
        if pos
            .len()
            .saturating_mul(neg.len())
            .saturating_add(rest.len())
            > MAX_LIA_CONSTRAINTS
        {
            return None;
        }
        for (ra, ca) in &pos {
            for (rb, cb) in &neg {
                let neg_cb = cb.checked_neg()?;
                let g = gcd_i128(*ca, neg_cb);
                let ma = neg_cb / g;
                let mb = *ca / g;
                let (coeffs, bound) =
                    combine_rows(&ra.coeffs, ra.bound, ma, &rb.coeffs, mb, rb.bound)?;
                let id = next_id;
                next_id += 1;
                steps.push(LiaStep::FmCombine {
                    a_idx: ra.id,
                    b_idx: rb.id,
                    m_a: ma,
                    m_b: mb,
                    out_idx: id,
                });
                let row = tighten_row(coeffs, bound, id, &mut steps, &mut next_id)?;
                if row.coeffs.is_empty() && row.bound < 0 {
                    steps.push(LiaStep::Contradiction { row_idx: row.id });
                    return Some(steps);
                }
                rest.push(row);
            }
        }
        rows = rest;
    }
    None
}

fn tighten_row(
    mut coeffs: BTreeMap<String, i128>,
    mut bound: i128,
    mut id: usize,
    steps: &mut Vec<LiaStep>,
    next_id: &mut usize,
) -> Option<Row> {
    if !coeffs.is_empty() {
        let g = row_gcd(&coeffs);
        if g > 1 {
            let new_id = *next_id;
            *next_id += 1;
            let divided: BTreeMap<String, i128> =
                coeffs.iter().map(|(k, &v)| (k.clone(), v / g)).collect();
            bound = bound.div_euclid(g);
            coeffs = divided;
            steps.push(LiaStep::GcdTighten {
                in_idx: id,
                divisor: g,
                out_idx: new_id,
            });
            id = new_id;
        }
    }
    Some(Row { coeffs, bound, id })
}

pub fn verify_lia_cert(branch: &[IndLit], cert: &LiaBranchCert) -> Result<(), String> {
    if cert.steps.is_empty() {
        return Err("empty LIA certificate".to_string());
    }
    let mut rows: BTreeMap<usize, (BTreeMap<String, i128>, i128)> = BTreeMap::new();
    for step in &cert.steps {
        match step {
            LiaStep::DirectFalse { lit_idx } => match branch.get(*lit_idx) {
                Some(IndLit::False) => return Ok(()),
                Some(IndLit::IntLe { coeffs, bound }) if coeffs.is_empty() && *bound < 0 => {
                    return Ok(());
                }
                _ => return Err("invalid DirectFalse step".to_string()),
            },
            LiaStep::BoolConflict { a_idx, b_idx } => {
                let (Some(a), Some(b)) = (branch.get(*a_idx), branch.get(*b_idx)) else {
                    return Err("BoolConflict index out of range".to_string());
                };
                let ok = match (a, b) {
                    (IndLit::BoolIs(x, vx), IndLit::BoolIs(y, vy)) => x == y && vx != vy,
                    (IndLit::BoolIs(x, vx), IndLit::BoolNot(y, vy))
                    | (IndLit::BoolNot(x, vx), IndLit::BoolIs(y, vy)) => x == y && vx == vy,
                    _ => false,
                };
                return if ok {
                    Ok(())
                } else {
                    Err("invalid BoolConflict step".to_string())
                };
            }
            LiaStep::StrConflict { a_idx, b_idx } => {
                let (Some(a), Some(b)) = (branch.get(*a_idx), branch.get(*b_idx)) else {
                    return Err("StrConflict index out of range".to_string());
                };
                let ok = match (a, b) {
                    (IndLit::StrIs(x, vx), IndLit::StrIs(y, vy)) => x == y && vx != vy,
                    (IndLit::StrIs(x, vx), IndLit::StrNot(y, vy))
                    | (IndLit::StrNot(x, vx), IndLit::StrIs(y, vy)) => x == y && vx == vy,
                    _ => false,
                };
                return if ok {
                    Ok(())
                } else {
                    Err("invalid StrConflict step".to_string())
                };
            }
            LiaStep::CongruenceConflict { eq_chain, ne_idx } => {
                let Some(IndLit::TermNe(src, dst)) = branch.get(*ne_idx) else {
                    return Err("CongruenceConflict missing TermNe".to_string());
                };
                let mut cur = src.as_str();
                for &eidx in eq_chain {
                    let Some(IndLit::TermEq(a, b)) = branch.get(eidx) else {
                        return Err("CongruenceConflict edge is not TermEq".to_string());
                    };
                    if a == cur {
                        cur = b.as_str();
                    } else if b == cur {
                        cur = a.as_str();
                    } else {
                        return Err("CongruenceConflict chain disconnected".to_string());
                    }
                }
                return if cur == dst.as_str() {
                    Ok(())
                } else {
                    Err("CongruenceConflict chain does not reach target".to_string())
                };
            }
            LiaStep::SeedInt { lit_idx, out_idx } => {
                let Some(IndLit::IntLe { coeffs, bound }) = branch.get(*lit_idx) else {
                    return Err("SeedInt missing IntLe literal".to_string());
                };
                if rows.contains_key(out_idx) {
                    return Err("duplicate SeedInt row id".to_string());
                }
                let clean: BTreeMap<String, i128> = coeffs
                    .iter()
                    .filter(|(_, &v)| v != 0)
                    .map(|(k, &v)| (k.clone(), v))
                    .collect();
                rows.insert(*out_idx, (clean, *bound));
            }
            LiaStep::GcdTighten {
                in_idx,
                divisor,
                out_idx,
            } => {
                if *divisor < 2 || rows.contains_key(out_idx) {
                    return Err("invalid GcdTighten step".to_string());
                }
                let (coeffs, bound) = rows
                    .get(in_idx)
                    .ok_or_else(|| "GcdTighten missing input row".to_string())?;
                let mut divided = BTreeMap::new();
                for (k, &v) in coeffs {
                    if v % *divisor != 0 {
                        return Err("GcdTighten divisor does not divide coefficient".to_string());
                    }
                    divided.insert(k.clone(), v / *divisor);
                }
                rows.insert(*out_idx, (divided, bound.div_euclid(*divisor)));
            }
            LiaStep::FmCombine {
                a_idx,
                b_idx,
                m_a,
                m_b,
                out_idx,
            } => {
                if *m_a <= 0 || *m_b <= 0 || rows.contains_key(out_idx) {
                    return Err("invalid FmCombine multipliers or id".to_string());
                }
                let (ac, ab) = rows
                    .get(a_idx)
                    .ok_or_else(|| "FmCombine missing row a".to_string())?;
                let (bc, bb) = rows
                    .get(b_idx)
                    .ok_or_else(|| "FmCombine missing row b".to_string())?;
                let (coeffs, bound) = combine_rows(ac, *ab, *m_a, bc, *m_b, *bb)
                    .ok_or_else(|| "FmCombine overflow".to_string())?;
                rows.insert(*out_idx, (coeffs, bound));
            }
            LiaStep::Contradiction { row_idx } => {
                let (coeffs, bound) = rows
                    .get(row_idx)
                    .ok_or_else(|| "Contradiction missing row".to_string())?;
                if coeffs.is_empty() && *bound < 0 {
                    return Ok(());
                }
                return Err("Contradiction row is not contradictory".to_string());
            }
        }
    }
    Err("LIA certificate ended without contradiction".to_string())
}
