use tla_msg::{ec, sink};
use tla_value::error::VResult;

use super::liveness::Liveness;
use super::Checker;
use crate::liveness::machine_closure::MachineClosureResult;
use crate::replay::{self, Replayed};
use crate::report;

struct McRandomGuard(bool);

impl McRandomGuard {
    fn enter() -> Self {
        let previous = tla_eval::modules::random_worker();
        tla_eval::modules::set_random_worker(true);
        Self(previous)
    }
}

impl Drop for McRandomGuard {
    fn drop(&mut self) {
        tla_eval::modules::set_random_worker(self.0);
    }
}

impl Checker {
    pub(super) fn run_machine_closure_check(&mut self) -> VResult<()> {
        let Some(result) = self
            .liveness
            .as_ref()
            .and_then(Liveness::check_machine_closure)
        else {
            return Ok(());
        };
        tla_msg::telemetry::state().set_stage(tla_msg::telemetry::Stage::Liveness);
        match result {
            MachineClosureResult::Closed => Ok(()),
            MachineClosureResult::BudgetExceeded { visited, limit } => {
                let msg = format!(
                    "Machine closure check exceeded subset state budget ({visited} > {limit})."
                );
                sink::print_error(ec::GENERAL, &[msg]);
                self.error_code = ec::GENERAL;
                Ok(())
            }
            MachineClosureResult::Violated(violation) => {
                let msg = format!(
                    "Machine closure violated: reachable state has no fair continuation (reachable={}, fair_reachable={}).",
                    violation.reachable_count, violation.fair_reachable_count
                );
                sink::print_error(ec::TLC_TEMPORAL_PROPERTY_VIOLATED, &[]);
                sink::print_error(ec::GENERAL, &[msg]);
                sink::print_error(ec::TLC_COUNTER_EXAMPLE, &[]);
                self.print_machine_closure_witness(&violation.witness_path)?;
                self.error_code = ec::TLC_TEMPORAL_PROPERTY_VIOLATED;
                Ok(())
            }
        }
    }

    fn print_machine_closure_witness(&self, witness_path: &[u64]) -> VResult<()> {
        let _random_guard = McRandomGuard::enter();
        tla_eval::modules::reset_random();
        let mut previous: Option<Replayed> = None;
        for (index, &fingerprint) in witness_path.iter().enumerate() {
            let number = index as u64 + 1;
            let replayed = match &previous {
                None => replay::initial_by_fingerprint(&self.tool, fingerprint)?,
                Some(prev) => {
                    replay::next_by_fingerprint(&self.tool, fingerprint, &prev.state, index as u32)?
                }
            };
            match replayed {
                Some(step) => {
                    let text = self.tool.state_text_using(&step.state, self.use_view)?;
                    let fp = if step.state.all_assigned() {
                        self.tool.state_fingerprint(&step.state)?
                    } else {
                        u64::MAX
                    };
                    report::state(number, &step.info, &text, fp);
                    previous = Some(step);
                }
                None => {
                    report::state(
                        number,
                        "<State>",
                        &format!("/\\ fp = {fingerprint}"),
                        fingerprint,
                    );
                    previous = None;
                }
            }
        }
        Ok(())
    }
}
