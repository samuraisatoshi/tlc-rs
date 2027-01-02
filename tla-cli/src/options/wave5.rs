use super::parse_bool;

pub const OPTION_BLUEPRINT_JSON: &str = "--tlcrs-blueprint-json";
pub const OPTION_BLUEPRINT_FULL: &str = "--tlcrs-blueprint-full";
pub const OPTION_METRICS_JSON: &str = "--tlcrs-metrics-json";
pub const OPTION_WITNESS: &str = "--tlcrs-witness";
pub const OPTION_WITNESS_FULL: &str = "--tlcrs-witness-full";
pub const OPTION_WITNESS_MAX_STATES: &str = "--tlcrs-witness-max-states";
pub const OPTION_CHECK_REFINEMENT: &str = "--tlcrs-check-refinement";
pub const OPTION_TRACE_VALIDATE: &str = "--tlcrs-trace-validate";
pub const OPTION_TRACE_MAP: &str = "--tlcrs-trace-map";
pub const OPTION_TRACE_MAP_INIT: &str = "--tlcrs-trace-map-init";
pub const OPTION_INDUCTIVE_GAP: &str = "--tlcrs-inductive-gap";
pub const OPTION_INDUCTIVE_GAP_FULL: &str = "--tlcrs-inductive-gap-full";
pub const OPTION_INDUCTIVE_GAP_MAX_STATES: &str = "--tlcrs-inductive-gap-max-states";

const MAX_WITNESS_WAYPOINTS: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Wave5Requested {
    pub blueprint_json: Option<bool>,
    pub blueprint_full: Option<bool>,
    pub metrics_json: Option<bool>,
    pub witness: Option<Vec<String>>,
    pub witness_full: Option<bool>,
    pub witness_max_states: Option<usize>,
    pub check_refinement: Option<bool>,
    pub trace_validate: Option<String>,
    pub trace_map: Option<String>,
    pub trace_map_init: Option<String>,
    pub inductive_gap: Option<bool>,
    pub inductive_gap_full: Option<bool>,
    pub inductive_gap_max_states: Option<usize>,
}

impl Wave5Requested {
    pub fn apply_blueprint_json(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.blueprint_json = Some(match value {
            Some(text) => parse_bool(text, name)?,
            None => true,
        });
        Ok(())
    }

    pub fn apply_blueprint_full(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.blueprint_full = Some(match value {
            Some(text) => parse_bool(text, name)?,
            None => true,
        });
        Ok(())
    }

    pub fn apply_metrics_json(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.metrics_json = Some(match value {
            Some(text) => parse_bool(text, name)?,
            None => true,
        });
        Ok(())
    }

    pub fn apply_witness(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        let text = value
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("Error: expect comma-separated waypoint names for {name}."))?;
        let mut waypoints = Vec::new();
        for part in text.split(',') {
            let item = part.trim();
            if item.is_empty() {
                return Err(format!(
                    "Error: empty waypoint name in {name} argument '{text}'."
                ));
            }
            if item.chars().any(char::is_whitespace) {
                return Err(format!(
                    "Error: invalid waypoint name '{item}' in {name} (expected identifier)."
                ));
            }
            waypoints.push(item.to_string());
        }
        if waypoints.len() > MAX_WITNESS_WAYPOINTS {
            return Err(format!(
                "Error: {name} accepts at most {MAX_WITNESS_WAYPOINTS} waypoints (got {}).",
                waypoints.len()
            ));
        }
        self.witness = Some(waypoints);
        Ok(())
    }

    pub fn apply_witness_full(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.witness_full = Some(match value {
            Some(text) => parse_bool(text, name)?,
            None => true,
        });
        Ok(())
    }

    pub fn apply_witness_max_states(
        &mut self,
        value: Option<&str>,
        name: &str,
    ) -> Result<(), String> {
        let text = value
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("Error: expect a positive integer for {name}."))?;
        let count: usize = text
            .parse()
            .map_err(|_| format!("Error: invalid value '{text}' for {name} (expected >= 1)."))?;
        if count == 0 {
            return Err(format!(
                "Error: invalid value '0' for {name} (expected >= 1)."
            ));
        }
        self.witness_max_states = Some(count);
        Ok(())
    }

    pub fn apply_check_refinement(
        &mut self,
        value: Option<&str>,
        name: &str,
    ) -> Result<(), String> {
        self.check_refinement = Some(match value {
            Some(text) => parse_bool(text, name)?,
            None => true,
        });
        Ok(())
    }

    pub fn blueprint_enabled(&self) -> bool {
        self.blueprint_json == Some(true) || self.blueprint_full == Some(true)
    }

    pub fn blueprint_is_full(&self) -> bool {
        self.blueprint_full == Some(true)
    }

    pub fn metrics_json_enabled(&self) -> bool {
        self.metrics_json == Some(true)
    }

    pub fn witness_enabled(&self) -> bool {
        self.witness.is_some()
    }

    pub fn witness_waypoints(&self) -> &[String] {
        self.witness.as_deref().unwrap_or(&[])
    }

    pub fn witness_is_full(&self) -> bool {
        self.witness_full == Some(true)
    }

    pub fn witness_max_states(&self) -> Option<usize> {
        self.witness_max_states
    }

    pub fn check_refinement_enabled(&self) -> bool {
        self.check_refinement == Some(true)
    }

    pub fn trace_validate_enabled(&self) -> bool {
        self.trace_validate.is_some()
    }

    pub fn trace_map_init_enabled(&self) -> bool {
        self.trace_map_init.is_some()
    }

    pub fn apply_inductive_gap(&mut self, value: Option<&str>, name: &str) -> Result<(), String> {
        self.inductive_gap = Some(match value {
            Some(text) => parse_bool(text, name)?,
            None => true,
        });
        Ok(())
    }

    pub fn apply_inductive_gap_full(
        &mut self,
        value: Option<&str>,
        name: &str,
    ) -> Result<(), String> {
        self.inductive_gap_full = Some(match value {
            Some(text) => parse_bool(text, name)?,
            None => true,
        });
        Ok(())
    }

    pub fn apply_inductive_gap_max_states(
        &mut self,
        value: Option<&str>,
        name: &str,
    ) -> Result<(), String> {
        let text = value
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("Error: expect a positive integer for {name}."))?;
        let count: usize = text
            .parse()
            .map_err(|_| format!("Error: invalid value '{text}' for {name} (expected >= 1)."))?;
        if count == 0 {
            return Err(format!(
                "Error: invalid value '0' for {name} (expected >= 1)."
            ));
        }
        self.inductive_gap_max_states = Some(count);
        Ok(())
    }

    pub fn inductive_gap_enabled(&self) -> bool {
        self.inductive_gap == Some(true) || self.inductive_gap_full == Some(true)
    }

    pub fn inductive_gap_is_full(&self) -> bool {
        self.inductive_gap_full == Some(true)
    }

    pub fn inductive_gap_max_states(&self) -> Option<usize> {
        self.inductive_gap_max_states
    }

    pub fn validate_combinations(&self, other_standalone_active: bool) -> Result<(), String> {
        if self.inductive_gap == Some(false) && self.inductive_gap_full == Some(true) {
            return Err(
                "Error: --tlcrs-inductive-gap=off cannot be combined with --tlcrs-inductive-gap-full."
                    .to_string(),
            );
        }
        if !self.inductive_gap_enabled() && self.inductive_gap_max_states.is_some() {
            return Err(
                "Error: --tlcrs-inductive-gap-max-states requires --tlcrs-inductive-gap."
                    .to_string(),
            );
        }
        if self.blueprint_json == Some(false) && self.blueprint_full == Some(true) {
            return Err(
                "Error: --tlcrs-blueprint-json=off cannot be combined with --tlcrs-blueprint-full."
                    .to_string(),
            );
        }
        if !self.witness_enabled()
            && (self.witness_full == Some(true) || self.witness_max_states.is_some())
        {
            return Err(
                "Error: --tlcrs-witness-full and --tlcrs-witness-max-states require --tlcrs-witness."
                    .to_string(),
            );
        }
        if self.trace_map.is_some() && !self.trace_validate_enabled() {
            return Err("Error: --tlcrs-trace-map requires --tlcrs-trace-validate.".to_string());
        }
        let active_modes = usize::from(self.blueprint_enabled())
            + usize::from(self.metrics_json_enabled())
            + usize::from(self.witness_enabled())
            + usize::from(self.check_refinement_enabled())
            + usize::from(self.trace_validate_enabled())
            + usize::from(self.trace_map_init_enabled())
            + usize::from(self.inductive_gap_enabled());
        if active_modes > 1 {
            return Err(
                "Error: --tlcrs-blueprint-json, --tlcrs-metrics-json, --tlcrs-witness, --tlcrs-check-refinement, --tlcrs-trace-validate, --tlcrs-trace-map-init, and --tlcrs-inductive-gap cannot be combined."
                    .to_string(),
            );
        }
        if active_modes > 0 && other_standalone_active {
            return Err(
                "Error: wave 5 standalone flags cannot be combined with --tlcrs-audit, --tlcrs-ontology, --tlcrs-inductive, or --tlcrs-engine=symbolic."
                    .to_string(),
            );
        }
        Ok(())
    }
}
