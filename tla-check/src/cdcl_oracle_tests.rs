use super::*;

fn eval_clauses(clauses: &[Clause], model: &[Literal]) -> bool {
    clauses.iter().all(|clause| {
        clause.0.iter().any(|lit| {
            let assigned = model
                .binary_search_by_key(&lit.var, |m| m.var)
                .ok()
                .map(|idx| model[idx].positive)
                .unwrap_or(false);
            assigned == lit.positive
        })
    })
}

fn bruteforce_sat(num_vars: u32, clauses: &[Clause]) -> bool {
    let total = 1usize << num_vars;
    for mask in 0..total {
        let ok = clauses.iter().all(|clause| {
            clause.0.iter().any(|lit| {
                let val = ((mask >> (lit.var - 1)) & 1) == 1;
                val == lit.positive
            })
        });
        if ok {
            return true;
        }
    }
    false
}

fn pigeonhole_clauses(pigeons: u32, holes: u32) -> Vec<Clause> {
    let var = |p: u32, h: u32| -> u32 { p * holes + h + 1 };
    let mut clauses = Vec::new();
    for p in 0..pigeons {
        let lits = (0..holes).map(|h| Literal::pos(var(p, h))).collect();
        clauses.push(Clause(lits));
    }
    for h in 0..holes {
        for p1 in 0..pigeons {
            for p2 in (p1 + 1)..pigeons {
                clauses.push(Clause(vec![
                    Literal::neg(var(p1, h)),
                    Literal::neg(var(p2, h)),
                ]));
            }
        }
    }
    clauses
}

fn xorshift64(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

#[test]
fn cdcl_handles_sat_unsat_empty_tautology_and_invalid_var() {
    let oracle = CdclOracle;
    assert_eq!(oracle.solve(&[]), SatVerdict::Sat(Vec::new()));
    assert_eq!(oracle.solve(&[Clause(Vec::new())]), SatVerdict::Unsat);
    let taut = vec![Clause(vec![Literal::pos(1), Literal::neg(1)])];
    match oracle.solve(&taut) {
        SatVerdict::Sat(model) => assert!(eval_clauses(&taut, &model)),
        other => panic!("expected Sat for tautology, got {other:?}"),
    }
    let dup_sat = vec![
        Clause(vec![Literal::pos(1), Literal::pos(1), Literal::pos(2)]),
        Clause(vec![Literal::neg(1), Literal::neg(1)]),
    ];
    match oracle.solve(&dup_sat) {
        SatVerdict::Sat(model) => assert!(eval_clauses(&dup_sat, &model)),
        other => panic!("expected Sat for dup formula, got {other:?}"),
    }
    let unsat = vec![Clause(vec![Literal::pos(1)]), Clause(vec![Literal::neg(1)])];
    assert_eq!(oracle.solve(&unsat), SatVerdict::Unsat);
    let invalid = oracle.solve(&[Clause(vec![Literal::pos(0)])]);
    assert_eq!(
        invalid,
        SatVerdict::Unknown("literal variable index must be >= 1".to_string())
    );
    let invalid_with_empty = oracle.solve(&[Clause(Vec::new()), Clause(vec![Literal::pos(0)])]);
    assert_eq!(
        invalid_with_empty,
        SatVerdict::Unknown("literal variable index must be >= 1".to_string())
    );
}

#[test]
fn cdcl_handles_sparse_u32_max_variable_ids() {
    let oracle = CdclOracle;
    let v_low = 42u32;
    let v_mid = 1_000_000_000u32;
    let v_max = u32::MAX;
    let sat_clauses = vec![
        Clause(vec![Literal::pos(v_low), Literal::pos(v_max)]),
        Clause(vec![Literal::neg(v_low), Literal::pos(v_mid)]),
        Clause(vec![Literal::neg(v_max)]),
    ];
    match oracle.solve(&sat_clauses) {
        SatVerdict::Sat(model) => {
            assert_eq!(model.len(), 3);
            assert_eq!(model[0], Literal::pos(v_low));
            assert_eq!(model[1], Literal::pos(v_mid));
            assert_eq!(model[2], Literal::neg(v_max));
            assert!(eval_clauses(&sat_clauses, &model));
        }
        other => panic!("expected Sat for sparse IDs, got {other:?}"),
    }
    let unsat_clauses = vec![
        Clause(vec![Literal::pos(v_mid), Literal::pos(v_max)]),
        Clause(vec![Literal::neg(v_mid)]),
        Clause(vec![Literal::neg(v_max)]),
    ];
    assert_eq!(oracle.solve(&unsat_clauses), SatVerdict::Unsat);
}

#[test]
fn cdcl_detects_level_zero_conflicts_with_units_and_multilit_clauses() {
    let oracle = CdclOracle;
    let order_a = vec![
        Clause(vec![Literal::pos(1)]),
        Clause(vec![Literal::pos(2)]),
        Clause(vec![Literal::pos(3)]),
        Clause(vec![Literal::neg(1), Literal::neg(2), Literal::neg(3)]),
    ];
    let order_b = vec![
        Clause(vec![Literal::neg(1), Literal::neg(2), Literal::neg(3)]),
        Clause(vec![Literal::pos(3)]),
        Clause(vec![Literal::pos(2)]),
        Clause(vec![Literal::pos(1)]),
    ];
    let binary_chain = vec![
        Clause(vec![Literal::neg(1), Literal::pos(2)]),
        Clause(vec![Literal::neg(2), Literal::pos(3)]),
        Clause(vec![Literal::neg(3), Literal::neg(1)]),
        Clause(vec![Literal::pos(1)]),
    ];
    assert_eq!(oracle.solve(&order_a), SatVerdict::Unsat);
    assert_eq!(oracle.solve(&order_b), SatVerdict::Unsat);
    assert_eq!(oracle.solve(&binary_chain), SatVerdict::Unsat);
}

#[test]
fn cdcl_proves_pigeonhole_up_to_6_5_unsat() {
    let oracle = CdclOracle;
    assert_eq!(oracle.solve(&pigeonhole_clauses(3, 2)), SatVerdict::Unsat);
    assert_eq!(oracle.solve(&pigeonhole_clauses(4, 3)), SatVerdict::Unsat);
    assert_eq!(oracle.solve(&pigeonhole_clauses(5, 4)), SatVerdict::Unsat);
    assert_eq!(oracle.solve(&pigeonhole_clauses(6, 5)), SatVerdict::Unsat);
}

#[test]
fn cdcl_enforces_conflict_budget_and_activity_rescale() {
    let budget_result = solve_with_config(&pigeonhole_clauses(5, 4), 2, 100);
    assert_eq!(
        budget_result,
        SatVerdict::Unknown("conflict budget exceeded".to_string())
    );
    let mut state = CdclState::new(3, 100, 10, 1);
    state.var_inc = 6e99;
    state.bump_var(0);
    state.bump_var(0);
    assert!(state.activity[0].is_finite());
    assert!(state.var_inc.is_finite());
    assert!(state.var_inc < 1.0);
    assert!(state.activity[0] > 0.0);
}

#[test]
fn cdcl_handles_luby_boundaries_zero_config_and_large_clause_dedup() {
    let expected = [1, 1, 2, 1, 1, 2, 4];
    for (idx, &want) in expected.iter().enumerate() {
        assert_eq!(luby(idx), want);
    }
    assert_eq!(
        solve_with_config(&pigeonhole_clauses(3, 2), 0, 0),
        SatVerdict::Unknown("conflict budget exceeded".to_string())
    );
    let large_dup: Vec<Literal> = (0..1_000)
        .map(|i| Literal::pos(1 + (i % 50) as u32))
        .collect();
    let formula = vec![Clause(large_dup), Clause(vec![Literal::pos(1)])];
    match solve_with_config(&formula, 100, 0) {
        SatVerdict::Sat(model) => assert!(eval_clauses(&formula, &model)),
        other => panic!("expected Sat for large deduplicated clause, got {other:?}"),
    }
    let mut restart_formula = pigeonhole_clauses(5, 4);
    restart_formula.push(Clause(vec![Literal::pos(999)]));
    assert_eq!(
        solve_with_config(&restart_formula, DEFAULT_MAX_CONFLICTS, 1),
        SatVerdict::Unsat
    );
}

#[test]
fn cdcl_matches_bruteforce_oracle_on_500_mixed_formulas_with_restarts() {
    let mut rng = 0x5EED_CAFE_BABE_1234u64;
    for case_idx in 0..500usize {
        let n = 4 + (case_idx % 7) as u32;
        let m = (n as usize) * 2 + (case_idx % 18);
        let mut clauses = Vec::with_capacity(m);
        for _ in 0..m {
            let width = 1 + (xorshift64(&mut rng) % 6) as usize;
            let mut lits = Vec::with_capacity(width);
            for _ in 0..width {
                let var = 1 + (xorshift64(&mut rng) % n as u64) as u32;
                let positive = (xorshift64(&mut rng) & 1) == 1;
                lits.push(if positive {
                    Literal::pos(var)
                } else {
                    Literal::neg(var)
                });
            }
            clauses.push(Clause(lits));
        }
        let expected_sat = bruteforce_sat(n, &clauses);
        for restart_base in [100usize, 3usize] {
            match solve_with_config(&clauses, DEFAULT_MAX_CONFLICTS, restart_base) {
                SatVerdict::Sat(model) => {
                    assert!(
                        expected_sat,
                        "case {case_idx} rb={restart_base}: Sat on Unsat"
                    );
                    assert!(
                        eval_clauses(&clauses, &model),
                        "case {case_idx} rb={restart_base}: model fails clauses"
                    );
                }
                SatVerdict::Unsat => {
                    assert!(
                        !expected_sat,
                        "case {case_idx} rb={restart_base}: Unsat on Sat"
                    );
                }
                SatVerdict::Unknown(reason) => {
                    panic!("case {case_idx} rb={restart_base}: Unknown({reason})");
                }
            }
        }
    }
}

#[test]
fn cdcl_certified_emits_verified_lrat_and_drat_on_pigeonhole_and_fuzz() {
    use crate::proof_cert::{verify_drat, verify_lrat};

    let oracle = CdclOracle;
    for (p, h) in [(3, 2), (4, 3), (5, 4)] {
        let clauses = pigeonhole_clauses(p, h);
        match oracle.solve_certified(&clauses) {
            CertifiedSatVerdict::Unsat(cert) => {
                assert_eq!(verify_lrat(&clauses, &cert.steps), Ok(()));
                assert_eq!(verify_drat(&clauses, &cert.steps), Ok(()));
            }
            other => panic!("expected certified Unsat for PHP({p},{h}), got {other:?}"),
        }
    }

    let dup_unsat = vec![
        Clause(vec![Literal::pos(1), Literal::pos(1), Literal::pos(2)]),
        Clause(vec![Literal::neg(1), Literal::neg(1)]),
        Clause(vec![Literal::neg(2), Literal::neg(2)]),
    ];
    match oracle.solve_certified(&dup_unsat) {
        CertifiedSatVerdict::Unsat(cert) => {
            assert_eq!(verify_lrat(&dup_unsat, &cert.steps), Ok(()));
            assert_eq!(verify_drat(&dup_unsat, &cert.steps), Ok(()));
        }
        other => panic!("expected certified Unsat for dup_unsat, got {other:?}"),
    }

    let mut rng = 0xD00D_F00D_CAFE_5432u64;
    let mut unsat_count = 0usize;
    for case_idx in 0..220usize {
        let n = 4 + (case_idx % 6) as u32;
        let m = (n as usize) * 3 + (case_idx % 12);
        let mut clauses = Vec::with_capacity(m);
        for _ in 0..m {
            let width = 1 + (xorshift64(&mut rng) % 4) as usize;
            let mut lits = Vec::with_capacity(width);
            for _ in 0..width {
                let var = 1 + (xorshift64(&mut rng) % n as u64) as u32;
                let positive = (xorshift64(&mut rng) & 1) == 1;
                lits.push(if positive {
                    Literal::pos(var)
                } else {
                    Literal::neg(var)
                });
            }
            clauses.push(Clause(lits));
        }
        let expected_sat = bruteforce_sat(n, &clauses);
        for restart_base in [100usize, 2usize] {
            match solve_certified_with_config(&clauses, DEFAULT_MAX_CONFLICTS, restart_base) {
                CertifiedSatVerdict::Sat(model) => {
                    assert!(expected_sat, "case {case_idx} rb={restart_base}");
                    assert!(eval_clauses(&clauses, &model));
                }
                CertifiedSatVerdict::Unsat(cert) => {
                    assert!(!expected_sat, "case {case_idx} rb={restart_base}");
                    if let Err(err) = verify_lrat(&clauses, &cert.steps) {
                        panic!("case {case_idx} rb={restart_base} LRAT failed: {err}");
                    }
                    if let Err(err) = verify_drat(&clauses, &cert.steps) {
                        panic!("case {case_idx} rb={restart_base} DRAT failed: {err}");
                    }
                    unsat_count += 1;
                }
                CertifiedSatVerdict::Unknown(reason) => {
                    panic!("case {case_idx} rb={restart_base}: Unknown({reason})");
                }
            }
        }
    }
    assert!(
        unsat_count > 50,
        "expected >= 50 UNSAT certs, got {unsat_count}"
    );
}
