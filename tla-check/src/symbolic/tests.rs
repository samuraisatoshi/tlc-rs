use std::collections::BTreeMap;

use tla_sema::ontology_lean_ir::{LeanBinOp, LeanExpr, LeanType};

use super::bmc_kind::{run_bmc_and_kinduction, BmcKindOutcome};
use super::dbm::{try_verify_clock_zones, Bound, Dbm, DbmOutcome};
use super::pdr::{run_ic3_pdr, PdrOutcome};

fn iv(name: &str, primed: bool) -> LeanExpr {
    LeanExpr::StateVar {
        name: name.to_string(),
        primed,
        ty: LeanType::Int,
    }
}

fn bin(op: LeanBinOp, lhs: LeanExpr, rhs: LeanExpr) -> LeanExpr {
    LeanExpr::Binary {
        op,
        lhs: Box::new(lhs),
        rhs: Box::new(rhs),
    }
}

#[test]
fn dbm_canonical_elapse_reset_and_extrapolation() {
    let mut z = Dbm::new_zero(2);
    z.elapse();
    z.constrain(1, 0, Bound::Le(5));
    z.canonicalize();
    assert!(!z.is_empty());
    assert_eq!(z.get(2, 0), Bound::Le(5));
    z.reset(1, 0);
    z.canonicalize();
    assert_eq!(z.get(1, 0), Bound::Le(0));
    assert_eq!(z.get(0, 1), Bound::Le(0));
    assert_eq!(z.get(2, 1), Bound::Le(5));
    z.elapse();
    z.extrapolate(5);
    assert_eq!(z.get(1, 0), Bound::Inf);
}

#[test]
fn dbm_proves_safe_unbounded_clock_and_refutes_unsafe_clock() {
    let consts = BTreeMap::new();
    let vars = vec!["c1".to_string(), "c2".to_string()];
    let init = bin(
        LeanBinOp::And,
        bin(LeanBinOp::Eq, iv("c1", false), LeanExpr::IntLit(0)),
        bin(LeanBinOp::Eq, iv("c2", false), LeanExpr::IntLit(0)),
    );
    let tick = bin(
        LeanBinOp::And,
        bin(
            LeanBinOp::Eq,
            iv("c1", true),
            bin(LeanBinOp::Add, iv("c1", false), LeanExpr::IntLit(1)),
        ),
        bin(
            LeanBinOp::Eq,
            iv("c2", true),
            bin(LeanBinOp::Add, iv("c2", false), LeanExpr::IntLit(1)),
        ),
    );
    let reset_both = bin(
        LeanBinOp::And,
        bin(LeanBinOp::Ge, iv("c1", false), LeanExpr::IntLit(3)),
        bin(
            LeanBinOp::And,
            bin(LeanBinOp::Eq, iv("c1", true), LeanExpr::IntLit(0)),
            bin(LeanBinOp::Eq, iv("c2", true), LeanExpr::IntLit(0)),
        ),
    );
    let next = bin(LeanBinOp::Or, tick.clone(), reset_both);
    let safe_inv = bin(
        LeanBinOp::Le,
        bin(LeanBinOp::Sub, iv("c1", false), iv("c2", false)),
        LeanExpr::IntLit(0),
    );
    let got_safe = try_verify_clock_zones(&init, &next, &safe_inv, &vars, &consts);
    assert!(matches!(got_safe, Some(DbmOutcome::Proved { .. })));

    let unsafe_inv = bin(LeanBinOp::Le, iv("c1", false), LeanExpr::IntLit(2));
    let got_bad = try_verify_clock_zones(&init, &tick, &unsafe_inv, &vars, &consts);
    assert!(matches!(got_bad, Some(DbmOutcome::Refuted { .. })));
}

#[test]
fn bmc_finds_depth_three_bug_and_k_induction_proves_two_step_invariant() {
    let consts = BTreeMap::new();
    let vars = vec!["x".to_string()];
    let init = bin(LeanBinOp::Eq, iv("x", false), LeanExpr::IntLit(0));
    let next = bin(
        LeanBinOp::Eq,
        iv("x", true),
        bin(LeanBinOp::Add, iv("x", false), LeanExpr::IntLit(1)),
    );
    let bad_inv = bin(LeanBinOp::Lt, iv("x", false), LeanExpr::IntLit(3));
    let out = run_bmc_and_kinduction("Bad", &init, &next, &bad_inv, &vars, &consts, 6);
    assert!(matches!(out, BmcKindOutcome::Refuted { depth: 3, .. }));

    let vars2 = vec!["x".to_string(), "y".to_string()];
    let init2 = bin(
        LeanBinOp::And,
        bin(LeanBinOp::Eq, iv("x", false), LeanExpr::IntLit(0)),
        bin(LeanBinOp::Eq, iv("y", false), LeanExpr::IntLit(0)),
    );
    let next2 = bin(
        LeanBinOp::And,
        bin(
            LeanBinOp::Eq,
            iv("x", true),
            LeanExpr::Ite {
                cond: Box::new(bin(LeanBinOp::Eq, iv("x", false), LeanExpr::IntLit(0))),
                then_expr: Box::new(LeanExpr::IntLit(1)),
                else_expr: Box::new(LeanExpr::IntLit(0)),
            },
        ),
        bin(LeanBinOp::Eq, iv("y", true), iv("x", false)),
    );
    let inv2 = bin(
        LeanBinOp::Le,
        bin(LeanBinOp::Add, iv("x", false), iv("y", false)),
        LeanExpr::IntLit(1),
    );
    let k_out = run_bmc_and_kinduction("Pipe", &init2, &next2, &inv2, &vars2, &consts, 4);
    assert!(matches!(k_out, BmcKindOutcome::Proved { .. }));
}

#[test]
fn ic3_pdr_strengthens_non_inductive_invariant() {
    let consts = BTreeMap::new();
    let vars = vec!["x".to_string(), "y".to_string()];
    let init = bin(
        LeanBinOp::And,
        bin(LeanBinOp::Eq, iv("x", false), LeanExpr::IntLit(0)),
        bin(LeanBinOp::Eq, iv("y", false), LeanExpr::IntLit(0)),
    );
    let next = bin(
        LeanBinOp::And,
        bin(
            LeanBinOp::Eq,
            iv("x", true),
            bin(LeanBinOp::Add, iv("x", false), iv("y", false)),
        ),
        bin(
            LeanBinOp::Eq,
            iv("y", true),
            bin(LeanBinOp::Add, iv("y", false), LeanExpr::IntLit(1)),
        ),
    );
    let inv = bin(LeanBinOp::Ge, iv("x", false), LeanExpr::IntLit(0));
    let out = run_ic3_pdr("NonInd", &init, &next, &inv, &vars, &consts);
    assert!(
        matches!(out, PdrOutcome::Proved { .. }),
        "expected PDR proof, got {out:?}"
    );
}
