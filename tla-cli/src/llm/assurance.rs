#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssuranceSeal {
    pub tier: &'static str,
    pub flags: Vec<&'static str>,
    pub bounds: Vec<&'static str>,
}

pub fn from_run_options(ext_mode: bool, check_machine_closure: bool) -> Option<AssuranceSeal> {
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
        bounds.push("3b_core_i128");
    }
    if check_machine_closure {
        flags.push("--tlcrs-check-machine-closure");
        bounds.push("1b_finite_graph");
    }
    Some(AssuranceSeal {
        tier: "exact_finite_state_mc",
        flags,
        bounds,
    })
}
