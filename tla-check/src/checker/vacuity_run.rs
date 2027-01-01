use tla_msg::{ec, sink};

use super::Checker;
use crate::options::VacuityMode;

impl Checker {
    pub(super) fn run_vacuity_check(&mut self) -> bool {
        let distinct = self.fps.len();
        if self.live_counterexample.is_some()
            || self.error_code != ec::NO_ERROR
            || !self.queue.is_empty()
            || self.stopped_by_limit
            || tla_eval::modules::stop_requested()
            || self.dfid.is_some()
            || self.recover.is_some()
            || self.recovered
            || distinct == 0
        {
            return false;
        }
        let Some(handle) = self.vacuity.as_mut() else {
            return false;
        };
        if handle.mode == VacuityMode::Off {
            return false;
        }
        let findings = handle.state.unwitnessed();
        crate::engine::record_vacuity_report(findings.len());
        if findings.is_empty() {
            return false;
        }
        let prefix = match handle.mode {
            VacuityMode::Strict => "Error",
            VacuityMode::Warn => "Warning",
            VacuityMode::Off => return false,
        };
        for finding in &findings {
            sink::eprintln(&format!(
                "{prefix}: [{}] {}: obligation held vacuously across {distinct} reachable states ({}).",
                finding.kind.as_code(),
                finding.symbol,
                finding.formula,
            ));
        }
        if handle.mode == VacuityMode::Strict {
            handle.failed = true;
            return true;
        }
        false
    }

    pub(super) fn observe_vacuity(&self, unseen: bool, state: &tla_eval::state::State) {
        if let Some(vacuity) = self.vacuity.as_ref().filter(|_| unseen) {
            vacuity.observe(&self.tool, state);
        }
    }
}
