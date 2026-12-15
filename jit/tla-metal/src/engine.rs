use tla_flat::{Compiled, Engine, Machine, Trap};

use crate::error::MetalError;
use crate::expand::ExpandKernel;

pub struct Metal {
    expand: ExpandKernel,
    predicates: Vec<Machine>,
    slots: usize,
}

impl Metal {
    pub fn new(compiled: Compiled) -> Result<Metal, String> {
        let expand = ExpandKernel::new(&compiled).map_err(|error| error.to_string())?;
        let slots = compiled.next.state_slots as usize;
        let predicates = compiled.predicates.into_iter().map(Machine::new).collect();
        Ok(Metal {
            expand,
            predicates,
            slots,
        })
    }
}

impl Engine for Metal {
    fn name(&self) -> &str {
        "flat-metal"
    }

    fn slots(&self) -> usize {
        self.slots
    }

    fn prefers_level(&self) -> bool {
        true
    }

    fn successors(&mut self, state: &[u64], out: &mut Vec<u64>) -> Result<usize, Trap> {
        if state.len() != self.slots {
            return Err(Trap::BadAddress {
                region: "state",
                slot: state.len() as i64,
            });
        }
        let level = self.expand.expand(state, 1024).map_err(metal_trap)?;
        let count = level.successors.len() / self.slots.max(1);
        out.extend_from_slice(&level.successors);
        Ok(count)
    }

    fn expand_level(
        &mut self,
        states: &[u64],
        out: &mut Vec<u64>,
        parents: &mut Vec<u32>,
    ) -> Result<usize, Trap> {
        if !states.len().is_multiple_of(self.slots.max(1)) {
            return Err(Trap::BadAddress {
                region: "state",
                slot: states.len() as i64,
            });
        }
        let n = states.len() / self.slots.max(1);
        let cap = (n * 64).max(1024);
        let level = self.expand.expand(states, cap).map_err(metal_trap)?;
        let count = level.successors.len() / self.slots.max(1);
        assert_eq!(level.parents.len(), count);
        out.extend_from_slice(&level.successors);
        parents.clear();
        parents.extend_from_slice(&level.parents);
        Ok(count)
    }

    fn holds(&mut self, predicate: usize, state: &[u64]) -> Result<bool, Trap> {
        match self.predicates.get_mut(predicate) {
            Some(machine) => Ok(machine.evaluate(state)? != 0),
            None => Err(Trap::Program {
                code: u32::MAX,
                message: format!("no predicate {predicate}"),
            }),
        }
    }
}

fn metal_trap(error: MetalError) -> Trap {
    match error {
        MetalError::Hang { limit_ms } => Trap::Hang { limit_ms },
        other => Trap::Program {
            code: u32::MAX,
            message: other.to_string(),
        },
    }
}
