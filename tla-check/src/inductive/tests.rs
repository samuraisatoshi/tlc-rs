use std::collections::BTreeMap;

use super::lia_cert::{prove_branch_unsat, verify_lia_cert, IndLit, LiaBranchCert, LiaStep};

fn int_le(terms: &[(&str, i128)], bound: i128) -> IndLit {
    let mut coeffs = BTreeMap::new();
    for &(name, c) in terms {
        coeffs.insert(name.to_string(), c);
    }
    IndLit::IntLe { coeffs, bound }
}

#[test]
fn gcd_tightening_proves_parity_contradiction_with_verified_cert() {
    let branch = vec![int_le(&[("x", 2)], 1), int_le(&[("x", -2)], -1)];
    let cert = prove_branch_unsat(&branch).expect("parity unsat cert");
    assert_eq!(verify_lia_cert(&branch, &cert), Ok(()));
    assert!(cert
        .steps
        .iter()
        .any(|s| matches!(s, LiaStep::GcdTighten { divisor: 2, .. })));
}

#[test]
fn fm_combine_proves_multi_var_contradiction_and_rejects_tampering() {
    let branch = vec![
        int_le(&[("x", 1), ("y", -1)], 0),
        int_le(&[("y", 1)], 2),
        int_le(&[("x", -1)], -3),
    ];
    let cert = prove_branch_unsat(&branch).expect("fm unsat cert");
    assert_eq!(verify_lia_cert(&branch, &cert), Ok(()));

    let mut bad_mult = cert.clone();
    for step in &mut bad_mult.steps {
        if let LiaStep::FmCombine { m_a, .. } = step {
            *m_a = 0;
        }
    }
    assert!(verify_lia_cert(&branch, &bad_mult).is_err());

    let bad_div = LiaBranchCert {
        steps: vec![
            LiaStep::SeedInt {
                lit_idx: 0,
                out_idx: 0,
            },
            LiaStep::GcdTighten {
                in_idx: 0,
                divisor: 2,
                out_idx: 1,
            },
            LiaStep::Contradiction { row_idx: 1 },
        ],
    };
    assert!(verify_lia_cert(&branch, &bad_div).is_err());

    let non_contra = LiaBranchCert {
        steps: vec![
            LiaStep::SeedInt {
                lit_idx: 0,
                out_idx: 0,
            },
            LiaStep::Contradiction { row_idx: 0 },
        ],
    };
    assert!(verify_lia_cert(&branch, &non_contra).is_err());
}

#[test]
fn congruence_chain_proves_conflict_and_rejects_broken_chain() {
    let branch = vec![
        IndLit::TermEq("a".to_string(), "b".to_string()),
        IndLit::TermEq("b".to_string(), "c".to_string()),
        IndLit::TermNe("a".to_string(), "c".to_string()),
    ];
    let cert = prove_branch_unsat(&branch).expect("congruence cert");
    assert_eq!(verify_lia_cert(&branch, &cert), Ok(()));

    let broken = LiaBranchCert {
        steps: vec![LiaStep::CongruenceConflict {
            eq_chain: vec![0],
            ne_idx: 2,
        }],
    };
    assert!(verify_lia_cert(&branch, &broken).is_err());
}
