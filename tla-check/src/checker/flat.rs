use std::sync::Arc;

use tla_eval::state::{State, StateMut};
use tla_flat::Trap;
use tla_msg::{ec, sink};
use tla_value::error::VResult;
use tla_value::ValueError;

use super::flat_plan::FlatPlan;
use super::worker::NextAdapter;
use super::Entry;

impl NextAdapter<'_> {
    pub(super) fn flat_step(&mut self) -> VResult<bool> {
        let Some(mut plan) = self.checker.flat.take() else {
            return Ok(false);
        };
        let result = self.flat_run(&mut plan);
        self.checker.flat = Some(plan);
        result
    }

    pub(super) fn flat_level_batch(&mut self) -> VResult<bool> {
        let Some(mut plan) = self.checker.flat.take() else {
            return Ok(false);
        };
        let result = self.flat_level(&mut plan);
        self.checker.flat = Some(plan);
        result
    }

    fn flat_level(&mut self, plan: &mut FlatPlan) -> VResult<bool> {
        const BATCH: usize = 1 << 14;
        let slots = plan.layout.slots();
        let mut encode_failed = false;
        let count = {
            let layout = &plan.layout;
            let frontier = &mut plan.frontier;
            let parents = &mut plan.parent_meta;
            self.checker.queue.take_level_batch(BATCH, frontier, parents, |entry, out| {
                let mut values = Vec::with_capacity(slots);
                for value in entry.state.values() {
                    let Some(value) = value else {
                        encode_failed = true;
                        return false;
                    };
                    values.push(value);
                }
                let start = out.len();
                out.resize(start + slots, 0);
                if layout.encode(&values, &mut out[start..]).is_err() {
                    encode_failed = true;
                    out.truncate(start);
                    return false;
                }
                true
            })
        };
        if count == 0 {
            return Ok(false);
        }
        if encode_failed && plan.frontier.is_empty() {
            plan.report.outside_layout += 1;
            return Ok(false);
        }
        plan.out.clear();
        plan.parents.clear();
        let generated = match plan
            .engine
            .expand_level(&plan.frontier, &mut plan.out, &mut plan.parents)
        {
            Ok(n) => n,
            Err(Trap::Hang { limit_ms }) => {
                sink::eprintln(&format!(
                    "Error: tlc-rs stopped: a Metal expand level did not finish within {limit_ms} ms."
                ));
                tla_msg::limits::state().trip(
                    tla_msg::limits::Kind::Time,
                    limit_ms.div_ceil(1000).max(1),
                    limit_ms.div_ceil(1000).max(1),
                );
                return Err(ValueError::limit());
            }
            Err(_) => {
                plan.report.trapped += 1;
                for (index, (loc, fingerprint, level)) in plan.parent_meta.iter().enumerate() {
                    let row = &plan.frontier[index * slots..(index + 1) * slots];
                    self.checker
                        .queue
                        .enqueue_slots(*loc, *fingerprint, *level, row);
                }
                return Ok(false);
            }
        };
        assert_eq!(plan.parents.len(), generated);
        assert_eq!(plan.out.len(), generated * slots);
        if !self.flat_in_model(plan, generated, slots) {
            plan.report.trapped += 1;
            return Ok(false);
        }
        if plan.engine.owns_visited() {
            if !plan.visited_seeded {
                let seed = self.checker.fps.fingerprints();
                if let Err(Trap::Hang { limit_ms }) = plan.engine.seed_visited(&seed) {
                    sink::eprintln(&format!(
                        "Error: tlc-rs stopped: a Metal expand level did not finish within {limit_ms} ms."
                    ));
                    tla_msg::limits::state().trip(
                        tla_msg::limits::Kind::Time,
                        limit_ms.div_ceil(1000).max(1),
                        limit_ms.div_ceil(1000).max(1),
                    );
                    return Err(ValueError::limit());
                }
                plan.visited_seeded = true;
            }
            plan.successor_fp.clear();
            let tables: Vec<u64> = self
                .checker
                .tool
                .fp64
                .byte_tables()
                .iter()
                .flatten()
                .copied()
                .collect();
            if let Err(error) = plan
                .engine
                .prepare_hash(self.checker.tool.fp64.irred_poly(), &tables)
            {
                match error {
                    Trap::Hang { limit_ms } => {
                        sink::eprintln(&format!(
                            "Error: tlc-rs stopped: a Metal expand level did not finish within {limit_ms} ms."
                        ));
                        tla_msg::limits::state().trip(
                            tla_msg::limits::Kind::Time,
                            limit_ms.div_ceil(1000).max(1),
                            limit_ms.div_ceil(1000).max(1),
                        );
                        return Err(ValueError::limit());
                    }
                    _ => {
                        plan.report.trapped += 1;
                        return Ok(false);
                    }
                }
            }
            let mut bytes = Vec::new();
            let mut offsets = vec![0u32];
            let mut hashed = false;
            for index in 0..generated {
                let row = &plan.out[index * slots..(index + 1) * slots];
                match plan.layout.fingerprint_bytes(row, &mut bytes) {
                    Ok(()) => offsets.push(bytes.len() as u32),
                    Err(_) => {
                        hashed = false;
                        break;
                    }
                }
            }
            if offsets.len() == generated + 1 {
                match plan
                    .engine
                    .hash_bytes(&bytes, &offsets, &mut plan.successor_fp)
                {
                    Ok(true) => hashed = true,
                    Ok(false) => hashed = false,
                    Err(Trap::Hang { limit_ms }) => {
                        sink::eprintln(&format!(
                            "Error: tlc-rs stopped: a Metal expand level did not finish within {limit_ms} ms."
                        ));
                        tla_msg::limits::state().trip(
                            tla_msg::limits::Kind::Time,
                            limit_ms.div_ceil(1000).max(1),
                            limit_ms.div_ceil(1000).max(1),
                        );
                        return Err(ValueError::limit());
                    }
                    Err(_) => {
                        plan.report.trapped += 1;
                        return Ok(false);
                    }
                }
            }
            if !hashed {
                plan.successor_fp.clear();
                plan.successor_fp.reserve(generated);
                for index in 0..generated {
                    let row = &plan.out[index * slots..(index + 1) * slots];
                    let fingerprint = plan
                        .layout
                        .fingerprint(&self.checker.tool.fp64, row)
                        .unwrap_or_else(|error| {
                            panic!("the flat engine produced a bad state: {error}")
                        });
                    plan.successor_fp.push(fingerprint);
                }
            }
            if let Err(error) = plan
                .engine
                .filter_new(&plan.successor_fp, &mut plan.successor_new)
            {
                match error {
                    Trap::Hang { limit_ms } => {
                        sink::eprintln(&format!(
                            "Error: tlc-rs stopped: a Metal expand level did not finish within {limit_ms} ms."
                        ));
                        tla_msg::limits::state().trip(
                            tla_msg::limits::Kind::Time,
                            limit_ms.div_ceil(1000).max(1),
                            limit_ms.div_ceil(1000).max(1),
                        );
                        return Err(ValueError::limit());
                    }
                    _ => {
                        plan.report.trapped += 1;
                        return Ok(false);
                    }
                }
            }
        } else {
            plan.successor_fp.clear();
            plan.successor_new.clear();
        }
        plan.report.flat_states += count as u64;
        let mut by_parent: Vec<Vec<usize>> = vec![Vec::new(); plan.parent_meta.len()];
        for (index, parent) in plan.parents.iter().enumerate() {
            by_parent[*parent as usize].push(index);
        }
        for parent in 0..plan.parent_meta.len() {
            let (loc, fingerprint, level) = plan.parent_meta[parent];
            plan.row.clear();
            plan.row
                .extend_from_slice(&plan.frontier[parent * slots..(parent + 1) * slots]);
            let values = plan
                .layout
                .decode(&plan.row)
                .unwrap_or_else(|error| panic!("the flat frontier holds a bad row: {error}"));
            self.current = Entry {
                state: Arc::new(StateMut::from_values(values)),
                loc,
                fingerprint,
                level,
            };
            plan.row_live = true;
            self.checker.unseen_successors = 0;
            for &index in &by_parent[parent] {
                self.checker.generated += 1;
                if let Err(error) = self.guard(|this| this.flat_successor(plan, index, slots)) {
                    for rest in (parent + 1)..plan.parent_meta.len() {
                        let (loc, fingerprint, level) = plan.parent_meta[rest];
                        let row = &plan.frontier[rest * slots..(rest + 1) * slots];
                        self.checker
                            .queue
                            .enqueue_slots(loc, fingerprint, level, row);
                    }
                    return Err(error);
                }
            }
            self.checker
                .outdegree
                .add_sample(self.checker.unseen_successors);
            self.checker.unseen_successors = 0;
            if by_parent[parent].is_empty() && self.checker.check_deadlock {
                if let Err(error) = self.checker.do_next_set_err(
                    &self.current,
                    None,
                    ec::TLC_DEADLOCK_REACHED,
                    None,
                ) {
                    panic!("the deadlock trace could not be rebuilt: {}", error.message);
                }
                for rest in (parent + 1)..plan.parent_meta.len() {
                    let (loc, fingerprint, level) = plan.parent_meta[rest];
                    let row = &plan.frontier[rest * slots..(rest + 1) * slots];
                    self.checker
                        .queue
                        .enqueue_slots(loc, fingerprint, level, row);
                }
                return Ok(true);
            }
        }
        Ok(true)
    }


    fn flat_run(&mut self, plan: &mut FlatPlan) -> VResult<bool> {
        let slots = plan.layout.slots();
        let Some(count) = self.flat_successors(plan, slots) else {
            plan.report.interpreted_states += 1;
            return Ok(false);
        };
        if !self.flat_in_model(plan, count, slots) {
            plan.report.trapped += 1;
            return Ok(false);
        }
        plan.report.flat_states += 1;
        for index in 0..count {
            if index & 63 == 0 && tla_msg::limits::stopped() {
                return Err(ValueError::limit());
            }
            self.checker.generated += 1;
            self.guard(|this| this.flat_successor(plan, index, slots))?;
        }
        Ok(true)
    }

    fn flat_successors(&mut self, plan: &mut FlatPlan, slots: usize) -> Option<usize> {
        if !plan.row_live {
            let mut values = Vec::with_capacity(slots);
            for value in self.current.state.values() {
                values.push(value?);
            }
            plan.row.resize(slots, 0);
            if plan.layout.encode(&values, &mut plan.row).is_err() {
                plan.report.outside_layout += 1;
                return None;
            }
        }
        plan.out.clear();
        match plan.engine.successors(&plan.row, &mut plan.out) {
            Ok(count) => {
                assert!(
                    plan.out.len() == count * slots,
                    "the flat engine returned a successor buffer of the wrong size"
                );
                Some(count)
            }
            Err(_) => {
                plan.report.trapped += 1;
                None
            }
        }
    }

    fn flat_in_model(&mut self, plan: &mut FlatPlan, count: usize, slots: usize) -> bool {
        plan.model.clear();
        let base = self.checker.invariants.len();
        for index in 0..count {
            let row = &plan.out[index * slots..(index + 1) * slots];
            let mut inside = true;
            for constraint in 0..plan.constraints {
                match plan.engine.holds(base + constraint, row) {
                    Ok(true) => {}
                    Ok(false) => {
                        inside = false;
                        break;
                    }
                    Err(_) => return false,
                }
            }
            plan.model.push(inside);
        }
        true
    }

    fn flat_successor(&mut self, plan: &mut FlatPlan, index: usize, slots: usize) -> VResult<()> {
        plan.scratch.clear();
        plan.scratch
            .extend_from_slice(&plan.out[index * slots..(index + 1) * slots]);
        if !plan.model[index] {
            self.checker.publish();
            return if self.flat_invariants_fail(plan)? {
                Err(ValueError::stop())
            } else {
                Ok(())
            };
        }
        let fingerprint = if index < plan.successor_fp.len() {
            plan.successor_fp[index]
        } else {
            plan.layout
                .fingerprint(&self.checker.tool.fp64, &plan.scratch)
                .unwrap_or_else(|error| panic!("the flat engine produced a bad state: {error}"))
        };
        if plan.engine.owns_visited() {
            if index < plan.successor_new.len() && !plan.successor_new[index] {
                return Ok(());
            }
            let _ = self.checker.fps.put(fingerprint);
        } else if self.checker.fps.put(fingerprint) {
            return Ok(());
        }
        let parent = self.current.loc;
        let location = self.checker.trace.write_successor(parent, fingerprint);
        let level = self.checker.trace.level(location);
        self.checker.run_max_level = self.checker.run_max_level.max(level);
        self.checker.unseen_successors += 1;
        if self.flat_invariants_fail(plan)? {
            return Err(ValueError::stop());
        }
        let record = self.checker.trace.record(location);
        self.checker
            .queue
            .enqueue_slots(location, record.fingerprint, record.level, &plan.scratch);
        self.checker.publish();
        Ok(())
    }

    fn flat_invariants_fail(&mut self, plan: &mut FlatPlan) -> VResult<bool> {
        let mut violated = false;
        let mut doubtful = false;
        for index in 0..self.checker.invariants.len() {
            match plan.engine.holds(index, &plan.scratch) {
                Ok(true) => {}
                Ok(false) => {
                    violated = true;
                    break;
                }
                Err(_) => {
                    plan.report.trapped += 1;
                    doubtful = true;
                    break;
                }
            }
        }
        if !violated && !doubtful {
            return Ok(false);
        }
        let values = plan
            .layout
            .decode(&plan.scratch)
            .unwrap_or_else(|error| panic!("the flat engine produced a bad state: {error}"));
        let successor = Arc::new(StateMut::from_values(values));
        let entry = self.real_entry(plan);
        self.checker.publish();
        let view = State::Mut(Arc::clone(&successor));
        let found = self.check_invariants(&entry, &successor, &view)?;
        if violated && !found {
            panic!("the flat engine reports a violated invariant that the interpreter accepts");
        }
        Ok(found)
    }

    fn real_entry(&self, plan: &FlatPlan) -> Entry {
        let mut entry = self.current.clone();
        if plan.row_live {
            let values = plan
                .layout
                .decode(&plan.row)
                .unwrap_or_else(|error| panic!("the flat queue holds a bad row: {error}"));
            entry.state = Arc::new(StateMut::from_values(values));
        }
        entry
    }
}
