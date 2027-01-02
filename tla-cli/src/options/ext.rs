use tla_check::{ExtOptions, VacuityMode};

pub const OPTION_EXT: &str = "--tlcrs-ext";
pub const VARIABLE_EXT: &str = "TLCRS_EXT";
pub const OPTION_MACHINE_CLOSURE: &str = "--tlcrs-check-machine-closure";
pub const VARIABLE_MACHINE_CLOSURE: &str = "TLCRS_CHECK_MACHINE_CLOSURE";
pub const OPTION_AUDIT: &str = "--tlcrs-audit";
pub const VARIABLE_AUDIT: &str = "TLCRS_AUDIT";
pub const OPTION_AUDIT_STRICT: &str = "--tlcrs-audit-strict";
pub const VARIABLE_AUDIT_STRICT: &str = "TLCRS_AUDIT_STRICT";
pub const OPTION_VACUITY: &str = "--tlcrs-check-vacuity";
pub const VARIABLE_VACUITY: &str = "TLCRS_CHECK_VACUITY";
pub const OPTION_ONTOLOGY: &str = "--tlcrs-ontology";
pub const VARIABLE_ONTOLOGY: &str = "TLCRS_ONTOLOGY";
pub const OPTION_ONTOLOGY_TURTLE: &str = "--tlcrs-ontology-turtle";
pub const OPTION_ONTOLOGY_LEAN: &str = "--tlcrs-ontology-lean";
pub const OPTION_INDUCTIVE: &str = "--tlcrs-inductive";
pub const VARIABLE_INDUCTIVE: &str = "TLCRS_INDUCTIVE";
pub const OPTION_INDUCTIVE_SMT: &str = "--tlcrs-inductive-smt";
pub const OPTION_PROOF_CERT: &str = "--tlcrs-proof-cert";
pub const OPTION_ENGINE: &str = "--tlcrs-engine";
pub const OPTION_SYMBOLIC_DEPTH: &str = "--tlcrs-symbolic-depth";
pub const VARIABLE_SYMBOLIC_DEPTH: &str = "TLCRS_SYMBOLIC_DEPTH";
#[path = "wave5.rs"]
pub mod wave5;

pub use wave5::{
    OPTION_BLUEPRINT_FULL, OPTION_BLUEPRINT_JSON, OPTION_CHECK_REFINEMENT, OPTION_INDUCTIVE_GAP,
    OPTION_INDUCTIVE_GAP_FULL, OPTION_INDUCTIVE_GAP_MAX_STATES, OPTION_METRICS_JSON,
    OPTION_TRACE_MAP, OPTION_TRACE_MAP_INIT, OPTION_TRACE_VALIDATE, OPTION_WITNESS,
    OPTION_WITNESS_FULL, OPTION_WITNESS_MAX_STATES,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditMode {
    Off,
    Warn,
    Preflight,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Requested {
    pub ext: Option<bool>,
    pub check_machine_closure: Option<bool>,
    pub audit: Option<AuditMode>,
    pub audit_strict: Option<bool>,
    pub vacuity: Option<VacuityMode>,
    pub ontology: Option<bool>,
    pub ontology_turtle: Option<String>,
    pub ontology_lean: Option<String>,
    pub inductive: Option<bool>,
    pub inductive_smt: Option<String>,
    pub proof_cert: Option<String>,
    pub symbolic_engine: Option<bool>,
    pub symbolic_depth: Option<usize>,
    pub wave5: wave5::Wave5Requested,
}

impl Requested {
    pub fn apply_ext(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.ext = Some(match value {
            Some(text) => parse_bool(text, name)?,
            None => true,
        });
        Ok(())
    }

    pub fn apply_machine_closure(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.check_machine_closure = Some(match value {
            Some(text) => parse_bool(text, name)?,
            None => true,
        });
        Ok(())
    }

    pub fn apply_audit(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.audit = Some(match value {
            Some(text) => parse_audit_mode(text, name)?,
            None => AuditMode::Preflight,
        });
        Ok(())
    }

    pub fn apply_audit_strict(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.audit_strict = Some(match value {
            Some(text) => parse_bool(text, name)?,
            None => true,
        });
        Ok(())
    }

    pub fn apply_vacuity(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.vacuity = Some(match value {
            Some(text) => parse_vacuity_mode(text, name)?,
            None => VacuityMode::Warn,
        });
        Ok(())
    }

    pub fn apply_ontology(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.ontology = Some(match value {
            Some(text) => parse_bool(text, name)?,
            None => true,
        });
        Ok(())
    }

    pub fn apply_ontology_turtle(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.ontology_turtle = Some(parse_path(value, name)?);
        Ok(())
    }

    pub fn apply_ontology_lean(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.ontology_lean = Some(parse_path(value, name)?);
        Ok(())
    }

    pub fn apply_inductive(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.inductive = Some(match value {
            Some(text) => parse_bool(text, name)?,
            None => true,
        });
        Ok(())
    }

    pub fn apply_inductive_smt(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.inductive_smt = Some(parse_path(value, name)?);
        Ok(())
    }

    pub fn apply_proof_cert(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.proof_cert = Some(parse_path(value, name)?);
        Ok(())
    }

    pub fn apply_engine(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        let text = value
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("Error: expect 'symbolic' for {name} option."))?;
        match text.to_ascii_lowercase().as_str() {
            "symbolic" => {
                self.symbolic_engine = Some(true);
                Ok(())
            }
            other => Err(format!(
                "Error: invalid value '{other}' for {name} (expected symbolic)."
            )),
        }
    }

    pub fn apply_symbolic_depth(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        let text = value
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("Error: expect an integer depth (1..=64) for {name}."))?;
        self.symbolic_depth = Some(parse_symbolic_depth(text, name)?);
        Ok(())
    }

    pub fn apply_blueprint_json(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.wave5.apply_blueprint_json(value, name)
    }

    pub fn apply_blueprint_full(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.wave5.apply_blueprint_full(value, name)
    }

    pub fn apply_metrics_json(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.wave5.apply_metrics_json(value, name)
    }

    pub fn apply_witness(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.wave5.apply_witness(value, name)
    }

    pub fn apply_witness_full(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.wave5.apply_witness_full(value, name)
    }

    pub fn apply_witness_max_states(
        &mut self,
        value: Option<&str>,
        name: &str,
    ) -> Result<(), String> {
        self.wave5.apply_witness_max_states(value, name)
    }

    pub fn apply_check_refinement(
        &mut self,
        value: Option<&str>,
        name: &str,
    ) -> Result<(), String> {
        self.wave5.apply_check_refinement(value, name)
    }

    pub fn apply_trace_validate(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.wave5.trace_validate = Some(parse_path(value, name)?);
        Ok(())
    }

    pub fn apply_trace_map(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.wave5.trace_map = Some(parse_path(value, name)?);
        Ok(())
    }

    pub fn apply_trace_map_init(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.wave5.trace_map_init = Some(parse_path(value, name)?);
        Ok(())
    }

    pub fn audit_enabled(&self) -> bool {
        self.audit == Some(AuditMode::Preflight)
    }

    pub fn audit_warn_enabled(&self) -> bool {
        matches!(self.audit, None | Some(AuditMode::Warn)) && !self.audit_strict_enabled()
    }

    pub fn audit_strict_enabled(&self) -> bool {
        self.audit_strict == Some(true)
    }

    pub fn ontology_enabled(&self) -> bool {
        self.ontology == Some(true)
    }

    pub fn has_ontology_outputs(&self) -> bool {
        self.ontology_turtle.is_some() || self.ontology_lean.is_some()
    }

    pub fn inductive_enabled(&self) -> bool {
        self.inductive == Some(true) || (self.inductive.is_none() && self.inductive_smt.is_some())
    }

    pub fn symbolic_enabled(&self) -> bool {
        self.symbolic_engine == Some(true)
    }

    pub fn symbolic_max_depth(&self) -> usize {
        self.symbolic_depth
            .unwrap_or(tla_check::symbolic::DEFAULT_SYMBOLIC_DEPTH)
    }

    pub fn blueprint_enabled(&self) -> bool {
        self.wave5.blueprint_enabled()
    }

    pub fn blueprint_is_full(&self) -> bool {
        self.wave5.blueprint_is_full()
    }

    pub fn metrics_json_enabled(&self) -> bool {
        self.wave5.metrics_json_enabled()
    }

    pub fn witness_enabled(&self) -> bool {
        self.wave5.witness_enabled()
    }

    pub fn witness_waypoints(&self) -> &[String] {
        self.wave5.witness_waypoints()
    }

    pub fn witness_is_full(&self) -> bool {
        self.wave5.witness_is_full()
    }

    pub fn witness_max_states(&self) -> Option<usize> {
        self.wave5.witness_max_states()
    }

    pub fn check_refinement_enabled(&self) -> bool {
        self.wave5.check_refinement_enabled()
    }

    pub fn fill_env(
        &mut self,
        lookup: &dyn Fn(&str) -> Option<String>,
        hashed: &mut Vec<(String, String)>,
    ) -> Result<(), String> {
        if self.ext.is_none() {
            if let Some(text) = lookup(VARIABLE_EXT).filter(|t| !t.trim().is_empty()) {
                self.ext = Some(parse_bool(&text, VARIABLE_EXT)?);
            }
        }
        if self.check_machine_closure.is_none() {
            if let Some(text) = lookup(VARIABLE_MACHINE_CLOSURE).filter(|t| !t.trim().is_empty()) {
                self.check_machine_closure = Some(parse_bool(&text, VARIABLE_MACHINE_CLOSURE)?);
            }
        }
        if self.audit.is_none() {
            if let Some(text) = lookup(VARIABLE_AUDIT).filter(|t| !t.trim().is_empty()) {
                self.audit = Some(parse_audit_mode(&text, VARIABLE_AUDIT)?);
            }
        }
        if self.audit_strict.is_none() {
            if let Some(text) = lookup(VARIABLE_AUDIT_STRICT).filter(|t| !t.trim().is_empty()) {
                self.audit_strict = Some(parse_bool(&text, VARIABLE_AUDIT_STRICT)?);
            }
        }
        if self.vacuity.is_none() {
            if let Some(text) = lookup(VARIABLE_VACUITY).filter(|t| !t.trim().is_empty()) {
                self.vacuity = Some(parse_vacuity_mode(&text, VARIABLE_VACUITY)?);
            }
        }
        if self.ontology.is_none() {
            if let Some(text) = lookup(VARIABLE_ONTOLOGY).filter(|t| !t.trim().is_empty()) {
                self.ontology = Some(parse_bool(&text, VARIABLE_ONTOLOGY)?);
            }
        }
        if self.inductive.is_none() {
            if let Some(text) = lookup(VARIABLE_INDUCTIVE).filter(|t| !t.trim().is_empty()) {
                self.inductive = Some(parse_bool(&text, VARIABLE_INDUCTIVE)?);
            }
        }
        if self.symbolic_depth.is_none() {
            if let Some(text) = lookup(VARIABLE_SYMBOLIC_DEPTH).filter(|t| !t.trim().is_empty()) {
                self.symbolic_depth = Some(parse_symbolic_depth(&text, VARIABLE_SYMBOLIC_DEPTH)?);
            }
        }
        self.validate_combinations()?;
        self.push_hashed(hashed);
        Ok(())
    }

    fn validate_combinations(&self) -> Result<(), String> {
        let has_ontology_out = self.has_ontology_outputs();
        if self.ontology == Some(false) && has_ontology_out {
            return Err(
                "Error: --tlcrs-ontology=off cannot be combined with ontology output flags."
                    .to_string(),
            );
        }
        if self.audit_enabled() && (self.ontology_enabled() || has_ontology_out) {
            return Err(
                "Error: --tlcrs-audit and --tlcrs-ontology cannot be combined.".to_string(),
            );
        }
        if self.audit_strict_enabled() && self.ontology_enabled() {
            return Err(
                "Error: --tlcrs-audit and --tlcrs-ontology cannot be combined.".to_string(),
            );
        }
        if self.inductive == Some(false) && self.inductive_smt.is_some() {
            return Err(
                "Error: --tlcrs-inductive=off cannot be combined with --tlcrs-inductive-smt."
                    .to_string(),
            );
        }
        if self.inductive_enabled()
            && (self.audit_enabled()
                || self.audit_strict_enabled()
                || self.ontology_enabled()
                || has_ontology_out)
        {
            return Err(
                "Error: --tlcrs-inductive cannot be combined with --tlcrs-audit or --tlcrs-ontology."
                    .to_string(),
            );
        }
        if self.symbolic_enabled()
            && (self.inductive_enabled()
                || self.audit_enabled()
                || self.audit_strict_enabled()
                || self.ontology_enabled()
                || has_ontology_out)
        {
            return Err(
                "Error: --tlcrs-engine=symbolic cannot be combined with --tlcrs-inductive, --tlcrs-audit, or --tlcrs-ontology."
                    .to_string(),
            );
        }
        if self.proof_cert.is_some() && !self.inductive_enabled() && self.ext == Some(false) {
            return Err(
                "Error: --tlcrs-proof-cert requires --tlcrs-ext or --tlcrs-inductive.".to_string(),
            );
        }
        let other_standalone = self.audit_enabled()
            || self.audit_strict_enabled()
            || self.ontology_enabled()
            || has_ontology_out
            || self.inductive_enabled()
            || self.symbolic_enabled();
        self.wave5.validate_combinations(other_standalone)?;
        Ok(())
    }

    fn push_hashed(&self, hashed: &mut Vec<(String, String)>) {
        if self.ext == Some(false) {
            hashed.push((OPTION_EXT.to_string(), "0".to_string()));
        }
        if self.check_machine_closure == Some(false) {
            hashed.push((OPTION_MACHINE_CLOSURE.to_string(), "0".to_string()));
        }
        match self.audit {
            Some(AuditMode::Preflight) => hashed.push((OPTION_AUDIT.to_string(), "1".to_string())),
            Some(AuditMode::Off) => hashed.push((OPTION_AUDIT.to_string(), "0".to_string())),
            Some(AuditMode::Warn) | None => {}
        }
        if self.audit_strict == Some(true) {
            hashed.push((OPTION_AUDIT_STRICT.to_string(), "1".to_string()));
        }
        match self.vacuity {
            Some(VacuityMode::Warn) => {
                hashed.push((OPTION_VACUITY.to_string(), "warn".to_string()));
            }
            Some(VacuityMode::Strict) => {
                hashed.push((OPTION_VACUITY.to_string(), "strict".to_string()));
            }
            Some(VacuityMode::Off) | None => {}
        }
        if self.ontology == Some(true) {
            hashed.push((OPTION_ONTOLOGY.to_string(), "1".to_string()));
        }
        if self.inductive_enabled() {
            hashed.push((OPTION_INDUCTIVE.to_string(), "1".to_string()));
        }
        if self.symbolic_enabled() {
            hashed.push((OPTION_ENGINE.to_string(), "symbolic".to_string()));
        }
        if let Some(depth) = self.symbolic_depth {
            hashed.push((OPTION_SYMBOLIC_DEPTH.to_string(), depth.to_string()));
        }
    }

    pub fn resolve(&self) -> ExtOptions {
        ExtOptions {
            ext: self.ext.unwrap_or(true),
            check_machine_closure: self.check_machine_closure.unwrap_or(true),
            check_machine_closure_explicit: self.check_machine_closure == Some(true),
            audit_warn: self.audit_warn_enabled(),
            vacuity: self.vacuity.unwrap_or(VacuityMode::Off),
            ontology_turtle: self
                .ontology_turtle
                .as_deref()
                .map(std::path::PathBuf::from),
            ontology_lean: self.ontology_lean.as_deref().map(std::path::PathBuf::from),
            proof_cert: self.proof_cert.as_deref().map(std::path::PathBuf::from),
        }
    }
}

fn parse_path(value: Option<&str>, name: &str) -> Result<String, String> {
    value
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .ok_or_else(|| format!("Error: expect a file path for {name} option."))
}

fn parse_symbolic_depth(text: &str, name: &str) -> Result<usize, String> {
    let val: usize = text
        .trim()
        .parse()
        .map_err(|_| format!("Error: invalid value '{text}' for {name} (expected 1..=64)."))?;
    if (1..=64).contains(&val) {
        Ok(val)
    } else {
        Err(format!(
            "Error: invalid value '{val}' for {name} (expected 1..=64)."
        ))
    }
}

pub fn parse_audit_mode(text: &str, name: &str) -> Result<AuditMode, String> {
    match text.trim().to_ascii_lowercase().as_str() {
        "warn" => Ok(AuditMode::Warn),
        "1" | "on" | "true" => Ok(AuditMode::Preflight),
        "0" | "off" | "false" => Ok(AuditMode::Off),
        other => Err(format!(
            "Error: invalid value '{other}' for {name} (expected warn, on, off, 1, 0, true, or false)."
        )),
    }
}

pub fn parse_bool(text: &str, name: &str) -> Result<bool, String> {
    match text.trim().to_ascii_lowercase().as_str() {
        "1" | "on" | "true" => Ok(true),
        "0" | "off" | "false" => Ok(false),
        other => Err(format!(
            "Error: invalid value '{other}' for {name} (expected on, off, 1, 0, true, or false)."
        )),
    }
}

pub fn parse_vacuity_mode(text: &str, name: &str) -> Result<VacuityMode, String> {
    match text.trim().to_ascii_lowercase().as_str() {
        "warn" | "1" | "on" | "true" => Ok(VacuityMode::Warn),
        "strict" => Ok(VacuityMode::Strict),
        "off" | "0" | "false" => Ok(VacuityMode::Off),
        other => Err(format!(
            "Error: invalid value '{other}' for {name} (expected off, warn, strict, 1, 0, on, true, or false)."
        )),
    }
}
