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
        let path = value
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("Error: expect a file path for {name} option."))?;
        self.ontology_turtle = Some(path.to_string());
        Ok(())
    }

    pub fn apply_ontology_lean(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        let path = value
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("Error: expect a file path for {name} option."))?;
        self.ontology_lean = Some(path.to_string());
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
        Ok(())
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
        }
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
        "0" | "off" | "false" => Ok(VacuityMode::Off),
        "warn" | "1" | "on" | "true" => Ok(VacuityMode::Warn),
        "strict" => Ok(VacuityMode::Strict),
        other => Err(format!(
            "Error: invalid value '{other}' for {name} (expected off, warn, strict, on, 1, 0, true, or false)."
        )),
    }
}
