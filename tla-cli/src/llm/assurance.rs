#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssuranceSeal {
    pub tier: &'static str,
    pub flags: Vec<&'static str>,
    pub bounds: Vec<&'static str>,
}

pub fn from_run_options(
    ext_mode: bool,
    check_machine_closure: bool,
    used_temporal_exists: bool,
    exact_backend_tag: &'static str,
) -> Option<AssuranceSeal> {
    from_run_options_with_certs(
        ext_mode,
        check_machine_closure,
        used_temporal_exists,
        exact_backend_tag,
        0,
    )
}

pub fn from_run_options_with_certs(
    ext_mode: bool,
    check_machine_closure: bool,
    used_temporal_exists: bool,
    exact_backend_tag: &'static str,
    proof_cert_count: usize,
) -> Option<AssuranceSeal> {
    from_run_options_extended(
        ext_mode,
        check_machine_closure,
        used_temporal_exists,
        false,
        false,
        exact_backend_tag,
        proof_cert_count,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn from_run_options_extended(
    ext_mode: bool,
    check_machine_closure: bool,
    used_temporal_exists: bool,
    used_ee_liveness: bool,
    used_sym_quotient: bool,
    exact_backend_tag: &'static str,
    proof_cert_count: usize,
) -> Option<AssuranceSeal> {
    if !ext_mode && !check_machine_closure {
        return None;
    }
    let mut flags = Vec::new();
    let mut bounds = Vec::new();
    if ext_mode {
        flags.push("--tlcrs-ext");
        bounds.push("2b_closure<=100000");
        bounds.push("2c_sym_lifted<=2000000");
        if used_sym_quotient {
            bounds.push("2c_on_the_fly_quotient");
        }
        bounds.push("3a_ee_tuples<=512");
        if used_ee_liveness {
            bounds.push("3a_liveness_witness");
        }
        if proof_cert_count > 0 {
            bounds.push("3a_lrat_verified");
        }
        bounds.push(exact_backend_tag);
    }
    if check_machine_closure {
        flags.push("--tlcrs-check-machine-closure");
        bounds.push("1b_finite_graph");
    }
    let tier = if used_temporal_exists && used_ee_liveness {
        "bounded_temporal_witness"
    } else if used_temporal_exists {
        "bounded_safety_witness"
    } else {
        "exact_finite_state_mc"
    };
    Some(AssuranceSeal {
        tier,
        flags,
        bounds,
    })
}

#[cfg(test)]
mod tests {
    use super::{from_run_options, from_run_options_extended, from_run_options_with_certs};

    #[test]
    fn omits_seal_when_no_ext_flags_active() {
        assert_eq!(from_run_options(false, false, false, "3b_core_i128"), None);
    }

    #[test]
    fn temporal_exists_switches_tier_to_bounded_safety_witness() {
        let bounded = from_run_options(true, false, true, "3b_core_i128").expect("seal");
        assert_eq!(bounded.tier, "bounded_safety_witness");
        assert!(bounded.bounds.contains(&"3b_core_i128"));
        assert!(!bounded.bounds.contains(&"3a_lrat_verified"));
        assert!(!bounded.bounds.contains(&"3a_liveness_witness"));
        assert!(!bounded.bounds.contains(&"2c_on_the_fly_quotient"));

        let certified =
            from_run_options_with_certs(true, false, true, "3b_big_rational", 1).expect("seal");
        assert!(certified.bounds.contains(&"3a_lrat_verified"));

        let temporal =
            from_run_options_extended(true, false, true, true, true, "3b_big_rational", 1)
                .expect("seal");
        assert_eq!(temporal.tier, "bounded_temporal_witness");
        assert!(temporal.bounds.contains(&"3a_liveness_witness"));
        assert!(temporal.bounds.contains(&"2c_on_the_fly_quotient"));

        let exact = from_run_options(true, false, false, "3b_big_rational").expect("seal");
        assert_eq!(exact.tier, "exact_finite_state_mc");
        assert!(exact.bounds.contains(&"3b_big_rational"));
        assert!(!exact.bounds.contains(&"3b_core_i128"));
    }
}
