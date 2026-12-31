use std::collections::HashSet;

use tla_flat::{Op, Region};
use tla_sema::graph::Nid;

use super::action::Pend;
use super::cx::Cx;
use super::value::{Env, Place, Res};

pub(super) const MAX_CDOT_DEPTH: usize = 4;

#[derive(Clone)]
pub(super) struct CdotFrame {
    pub rhs: Nid,
    pub env: Env,
    pub mid: u32,
    pub saved_dst: Option<u32>,
}

#[derive(Clone, Default)]
pub(super) struct CdotState {
    pub state_base: Option<u32>,
    pub dst_base: Option<u32>,
    pub cont: Vec<CdotFrame>,
}

impl Cx<'_> {
    pub(super) fn cdot_var_place(&self, index: usize, primed: bool) -> Place {
        let var = &self.layout.vars()[index];
        let (region, base) = match (primed, self.sink, self.cdot.as_ref()) {
            (true, Some((_, scratch)), _) => (Region::Scratch, scratch + var.offset as u32),
            (true, None, Some(c)) if c.dst_base.is_some() => {
                (Region::Scratch, c.dst_base.unwrap_or(0) + var.offset as u32)
            }
            (true, None, _) => (Region::Next, var.offset as u32),
            (false, _, Some(c)) if c.state_base.is_some() => (
                Region::Scratch,
                c.state_base.unwrap_or(0) + var.offset as u32,
            ),
            (false, _, _) => (Region::State, var.offset as u32),
        };
        Place::new(region, base, var.ty.clone())
    }

    pub(super) fn cdot_dst_base(&self) -> Option<u32> {
        self.cdot.as_ref().and_then(|c| c.dst_base)
    }

    pub(super) fn bound_var_nids(&self) -> HashSet<Nid> {
        self.vars
            .iter()
            .enumerate()
            .filter(|(i, _)| (self.assigned >> i) & 1 == 1)
            .map(|(_, &nid)| nid)
            .collect()
    }

    pub(super) fn push_cdot(&mut self, lhs: Nid, rhs: Nid, env: &Env) -> Res<Pend> {
        if !self.tool.ext_mode() {
            return Err("action composition is disabled in classic mode".to_string());
        }
        if self.sink.is_some() {
            return Err("action composition inside ENABLED falls back".to_string());
        }
        if self.assigned != 0 {
            return Err("action composition after assignment falls back".to_string());
        }
        let cdot = self.cdot.get_or_insert_with(CdotState::default);
        if cdot.cont.len() >= MAX_CDOT_DEPTH {
            return Err("action composition nests too deep for flat-jit".to_string());
        }
        let saved_dst = cdot.dst_base;
        let mid = self.b.scratch(self.layout.slots());
        let cdot = self.cdot.get_or_insert_with(CdotState::default);
        cdot.cont.push(CdotFrame {
            rhs,
            env: env.clone(),
            mid,
            saved_dst,
        });
        cdot.dst_base = Some(mid);
        Ok(Pend {
            node: lhs,
            env: env.clone(),
        })
    }

    pub(super) fn finish_cdot(&mut self) -> Res<bool> {
        let Some(frame) = self.cdot.as_mut().and_then(|c| c.cont.pop()) else {
            return Ok(false);
        };
        let (saved_state_base, saved_dst_base) = self
            .cdot
            .as_ref()
            .map_or((None, None), |c| (c.state_base, c.dst_base));
        let saved_assigned = self.assigned;
        let saved_mult = self.mult;
        let saved_var_flags = std::mem::replace(&mut self.var_flags, vec![None; self.vars.len()]);
        let saved_active_var = self.active_var;
        let saved_flags = self.flags.clone();
        if let Some(c) = self.cdot.as_mut() {
            c.state_base = Some(frame.mid);
            c.dst_base = frame.saved_dst;
        }
        self.assigned = 0;
        self.mult = None;
        self.active_var = None;
        let next = vec![Pend {
            node: frame.rhs,
            env: frame.env.clone(),
        }];
        let outcome = if let Some(count) = saved_mult {
            self.capture_path(|cx| cx.with_scratch_scope(|cx| cx.run(next)))
                .map(|(ops, ())| {
                    let var = self.b.reg();
                    let one = self.b.konst(1);
                    self.b.push(Op::ForRange {
                        var,
                        low: one,
                        high: count,
                        body: ops,
                    });
                })
        } else {
            self.with_scratch_scope(|cx| cx.run(next))
        };
        if let Some(c) = self.cdot.as_mut() {
            c.cont.push(frame);
            c.state_base = saved_state_base;
            c.dst_base = saved_dst_base;
        }
        self.assigned = saved_assigned;
        self.mult = saved_mult;
        self.var_flags = saved_var_flags;
        self.active_var = saved_active_var;
        self.flags = saved_flags;
        outcome?;
        Ok(true)
    }
}
