use tla_flat::{Compiled, Engine, Machine, Trap};
use tla_value::Fp64;

use crate::error::MetalError;
use crate::expand::ExpandKernel;
use crate::fingerprint::FingerprintKernel;
use crate::hash::HashKernel;
use crate::visited::VisitedTable;

pub struct Metal {
    expand: ExpandKernel,
    visited: VisitedTable,
    hash: Option<HashKernel>,
    fingerprint: Option<FingerprintKernel>,
    predicates: Vec<Machine>,
    slots: usize,
}

impl Metal {
    pub fn new(compiled: Compiled) -> Result<Metal, String> {
        let expand = ExpandKernel::new(&compiled).map_err(|error| error.to_string())?;
        let visited = VisitedTable::new(1 << 20).map_err(|error| error.to_string())?;
        let slots = compiled.next.state_slots as usize;
        let predicates = compiled.predicates.into_iter().map(Machine::new).collect();
        Ok(Metal {
            expand,
            visited,
            hash: None,
            fingerprint: None,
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

    fn owns_visited(&self) -> bool {
        true
    }

    fn seed_visited(&mut self, fingerprints: &[u64]) -> Result<(), Trap> {
        if fingerprints.is_empty() {
            return Ok(());
        }
        let mut flags = Vec::new();
        self.visited
            .insert_batch(fingerprints, &mut flags)
            .map_err(metal_trap)?;
        Ok(())
    }

    fn filter_new(
        &mut self,
        fingerprints: &[u64],
        is_new: &mut Vec<bool>,
    ) -> Result<(), Trap> {
        self.visited
            .insert_batch(fingerprints, is_new)
            .map_err(metal_trap)
    }

    fn prepare_hash(&mut self, irred: u64, _tables: &[u64]) -> Result<(), Trap> {
        if self.hash.is_some() {
            return Ok(());
        }
        let fp64 = Fp64::from_poly(irred);
        self.hash = Some(HashKernel::new(&fp64).map_err(metal_trap)?);
        Ok(())
    }

    fn hash_bytes(
        &mut self,
        bytes: &[u8],
        offsets: &[u32],
        out: &mut Vec<u64>,
    ) -> Result<bool, Trap> {
        let Some(hash) = self.hash.as_mut() else {
            return Ok(false);
        };
        hash.hash_batch(bytes, offsets, out).map_err(metal_trap)?;
        Ok(true)
    }

    fn prepare_fp_program(
        &mut self,
        ops: &[u32],
        blob: &[u8],
        max_bytes: u32,
        slots: u32,
        irred: u64,
        _tables: &[u64],
    ) -> Result<(), Trap> {
        if self.fingerprint.is_some() {
            return Ok(());
        }
        if max_bytes > 4096 {
            return Ok(());
        }
        let fp64 = Fp64::from_poly(irred);
        self.fingerprint = Some(
            FingerprintKernel::new(&fp64, ops, blob, max_bytes, slots).map_err(metal_trap)?,
        );
        Ok(())
    }

    fn fingerprint_level(
        &mut self,
        states: &[u64],
        out: &mut Vec<u64>,
    ) -> Result<bool, Trap> {
        let Some(kernel) = self.fingerprint.as_mut() else {
            return Ok(false);
        };
        kernel.fingerprint(states, out).map_err(metal_trap)?;
        Ok(true)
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
