use std::time::{Duration, Instant};

use tla_eval::tool::ToolInner;
use tla_value::error::VResult;

use crate::liveness::Counterexample;
use crate::report;

use super::order::graph_grew;
use super::Liveness;

const PERIODIC_FIRST: Duration = Duration::from_secs(3);
const PERIODIC_PERIOD: Duration = Duration::from_secs(60);
const PERIODIC_RATIO: f64 = 0.2;

impl Liveness {
    pub(crate) fn is_periodic_due(&self, periodic_started: Instant) -> bool {
        let due = self
            .next_periodic
            .unwrap_or(periodic_started + PERIODIC_FIRST);
        Instant::now() >= due
    }

    pub(crate) fn maybe_check(
        &mut self,
        tool: &ToolInner,
        started: Instant,
        periodic_started: Instant,
        threads: usize,
    ) -> VResult<Option<(Counterexample, u64)>> {
        if !self.has_properties || self.sym_es.is_some() {
            return Ok(None);
        }
        let now = Instant::now();
        let due = *self
            .next_periodic
            .get_or_insert(periodic_started + PERIODIC_FIRST);
        if now < due {
            return Ok(None);
        }
        self.next_periodic = Some(now + PERIODIC_PERIOD);
        let total = now.duration_since(started);
        let current_nodes = self.graph.node_count();
        let grew = graph_grew(current_nodes, self.nodes_at_last_check, self.spent, total);
        if !grew {
            return Ok(None);
        }
        if !total.is_zero() && self.spent.as_secs_f64() / total.as_secs_f64() > PERIODIC_RATIO {
            return Ok(None);
        }
        self.nodes_at_last_check = current_nodes;
        let check_started = Instant::now();
        let found = self.check_all_solutions(Some(tool), threads, false, true)?;
        let elapsed = check_started.elapsed();
        self.spent += elapsed;
        match found {
            Some(found) => Ok(Some((found, elapsed.as_millis() as u64))),
            None => {
                report::checking_temporal_props_end(elapsed.as_millis() as u64);
                Ok(None)
            }
        }
    }
}
