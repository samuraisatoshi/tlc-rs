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

    fn successors(&mut self, state: &[u64], out: &mut Vec<u64>) -> Result<usize, Trap> {
        if state.len() != self.slots {
            return Err(Trap::BadAddress {
                region: "state",
                slot: state.len() as i64,
            });
        }
        let found = self
            .expand
            .expand(state, 1024)
            .map_err(|error| metal_trap(error))?;
        let count = found.len() / self.slots;
        out.extend_from_slice(&found);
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
    Trap::Program {
        code: u32::MAX,
        message: error.to_string(),
    }
}
