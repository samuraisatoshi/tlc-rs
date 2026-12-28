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
    if !ext_mode && !check_machine_closure {
        return None;
    }
    let mut flags = Vec::new();
    let mut bounds = Vec::new();
    if ext_mode {
        flags.push("--tlcrs-ext");
        bounds.push("2b_closure<=100000");
        bounds.push("2c_sym_lifted<=2000000");
        bounds.push("3a_ee_tuples<=512");
        bounds.push(exact_backend_tag);
    }
    if check_machine_closure {
        flags.push("--tlcrs-check-machine-closure");
        bounds.push("1b_finite_graph");
    }
    let tier = if used_temporal_exists {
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
    use super::from_run_options;

    #[test]
    fn omits_seal_when_no_ext_flags_active() {
        assert_eq!(from_run_options(false, false, false, "3b_core_i128"), None);
    }

    #[test]
    fn temporal_exists_switches_tier_to_bounded_safety_witness() {
        let bounded = from_run_options(true, false, true, "3b_core_i128").expect("seal");
        assert_eq!(bounded.tier, "bounded_safety_witness");
        assert!(bounded.bounds.contains(&"3b_core_i128"));

        let exact = from_run_options(true, false, false, "3b_big_rational").expect("seal");
        assert_eq!(exact.tier, "exact_finite_state_mc");
        assert!(exact.bounds.contains(&"3b_big_rational"));
        assert!(!exact.bounds.contains(&"3b_core_i128"));
    }
}
