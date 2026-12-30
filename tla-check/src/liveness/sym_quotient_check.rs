use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use tla_eval::state::{State, StateMut};
use tla_eval::tool::ToolInner;
use tla_value::error::VResult;

use super::super::compact_check::check_compact_solution;
use super::super::compact_graph::{CompactBehaviorGraph, CompactStep};
use super::super::live_check::Counterexample;
use super::super::solution::OrderOfSolution;
use super::super::sym_emerson_sistla::{Aqg, MAX_LIFTED_STATES};
use super::super::while_plus::{
    check_while_plus_graph_with_mc, fair_reachable_fps, WhilePlusObligation,
};
use super::{permute_state, SymGroup, SymStabilizer};
use crate::checker::liveness::{EvalPlan, EvalScratch};

#[allow(clippy::too_many_arguments)]
pub(crate) fn check_on_the_fly(
    tool: &ToolInner,
    group: &SymGroup,
    stabilizer: &SymStabilizer,
    aqg: &Aqg,
    solutions: &[OrderOfSolution],
    plan: &EvalPlan,
    mc_bundle: Option<(&[OrderOfSolution], &EvalPlan)>,
    wp_bundle: Option<(&OrderOfSolution, &EvalPlan, &[WhilePlusObligation])>,
) -> VResult<Option<Option<Counterexample>>> {
    let (aqg_edges, aqg_inits, orbit_reps) = aqg;
    if stabilizer.subgroup.len() <= 1 || !group.closed {
        return Ok(None);
    }
    crate::engine::mark_sym_quotient_used();
    let mut main_graph = CompactBehaviorGraph::from_solutions(solutions, false);
    let mut mc_graph = mc_bundle.map(|(s, _)| CompactBehaviorGraph::from_solutions(s, false));
    let mut wp_graph = wp_bundle
        .map(|(s, _, _)| CompactBehaviorGraph::from_solutions(std::slice::from_ref(s), false));
    let mut main_plan = plan.unshared_copy_base();
    let mut mc_plan = mc_bundle.map(|(_, p)| p.unshared_copy_base());
    let mut wp_plan = wp_bundle.map(|(_, p, _)| p.unshared_copy_base());
    let mut main_scratch = EvalScratch::default();
    let mut mc_scratch = EvalScratch::default();
    let mut wp_scratch = EvalScratch::default();
    let (mut main_mult, mut mc_mult, mut wp_mult) = (1usize, 1usize, 1usize);

    let q_fp = |orbit: usize, cid: usize| -> u64 {
        ((orbit as u64) * (stabilizer.coset_count as u64 + 1) + cid as u64).wrapping_add(1)
    };
    let mut node_of_fp: HashMap<u64, (usize, usize)> = HashMap::new();
    let mut visited: HashSet<(usize, usize)> = HashSet::new();
    let mut queue: VecDeque<(usize, usize, Arc<StateMut>)> = VecDeque::new();

    for &(orbit_idx, g_idx) in aqg_inits {
        let cid = stabilizer.coset_of[g_idx];
        if visited.insert((orbit_idx, cid)) {
            let rep_g = stabilizer.coset_rep[cid];
            let state = permute_state(&orbit_reps[orbit_idx], &group.perms[rep_g])?;
            let fp = q_fp(orbit_idx, cid);
            node_of_fp.insert(fp, (orbit_idx, cid));
            let st_ref = State::Mut(Arc::clone(&state));
            if !solutions.is_empty() {
                main_graph.add_init(fp, &main_plan.eval_init_bits(tool, &st_ref)?);
            }
            if let (Some(g), Some(p)) = (mc_graph.as_mut(), mc_plan.as_mut()) {
                g.add_init(fp, &p.eval_init_bits(tool, &st_ref)?);
            }
            if let (Some(g), Some(p)) = (wp_graph.as_mut(), wp_plan.as_mut()) {
                g.add_init(fp, &p.eval_init_bits(tool, &st_ref)?);
            }
            queue.push_back((orbit_idx, cid, state));
        }
    }
    main_plan.finalize_init_activity();
    while let Some((orbit_idx, cid, cur_state)) = queue.pop_front() {
        if visited.len() > MAX_LIFTED_STATES {
            return Ok(None);
        }
        let rep_g = stabilizer.coset_rep[cid];
        let cur_fp = q_fp(orbit_idx, cid);
        let mut succs: Vec<(Arc<StateMut>, u64)> = Vec::new();
        let mut seen_succ_fp: HashSet<u64> = HashSet::new();
        for &(dst_orbit, gamma) in &aqg_edges[orbit_idx] {
            let g_next = group.mul[gamma][rep_g];
            let next_cid = stabilizer.coset_of[g_next];
            let dst_fp = q_fp(dst_orbit, next_cid);
            if visited.insert((dst_orbit, next_cid)) {
                let rep_next_g = stabilizer.coset_rep[next_cid];
                let rep_next_state =
                    permute_state(&orbit_reps[dst_orbit], &group.perms[rep_next_g])?;
                node_of_fp.insert(dst_fp, (dst_orbit, next_cid));
                queue.push_back((dst_orbit, next_cid, rep_next_state));
            }
            let dst_state = permute_state(&orbit_reps[dst_orbit], &group.perms[g_next])?;
            succs.push((dst_state, dst_fp));
            seen_succ_fp.insert(dst_fp);
        }
        if seen_succ_fp.insert(cur_fp) {
            succs.push((Arc::clone(&cur_state), cur_fp));
        }
        let cur_ref = State::Mut(cur_state);
        if !solutions.is_empty() {
            let step = main_plan.prepare_step(
                tool,
                &cur_ref,
                cur_fp,
                &succs,
                &mut main_mult,
                &mut main_scratch,
            )?;
            record_dup(&mut main_graph, &step);
        }
        if let (Some(g), Some(p)) = (mc_graph.as_mut(), mc_plan.as_mut()) {
            let step = p.prepare_step(
                tool,
                &cur_ref,
                cur_fp,
                &succs,
                &mut mc_mult,
                &mut mc_scratch,
            )?;
            record_dup(g, &step);
        }
        if let (Some(g), Some(p)) = (wp_graph.as_mut(), wp_plan.as_mut()) {
            let step = p.prepare_step(
                tool,
                &cur_ref,
                cur_fp,
                &succs,
                &mut wp_mult,
                &mut wp_scratch,
            )?;
            record_dup(g, &step);
        }
    }
    let fair_fps = mc_bundle
        .zip(mc_graph.as_ref())
        .map(|((mc_sols, _), mc_g)| fair_reachable_fps(mc_sols, mc_g));
    if let (Some((_, _, obligations)), Some(wp_g)) = (wp_bundle, &wp_graph) {
        let fair_mask = fair_fps.as_ref().map(|fps| {
            (0..wp_g.node_count())
                .map(|idx| fps.contains(&wp_g.node_fp(idx)))
                .collect::<Vec<bool>>()
        });
        let mc_ctx = mc_bundle.zip(mc_graph.as_ref()).map(|((s, _), g)| (s, g));
        if let Some(mut cex) =
            check_while_plus_graph_with_mc(obligations, wp_g, fair_mask.as_deref(), mc_ctx)
        {
            return if reconstruct_concrete_lasso(
                tool,
                group,
                stabilizer,
                aqg,
                &node_of_fp,
                &mut cex,
            )? {
                Ok(Some(Some(cex)))
            } else {
                Ok(None)
            };
        }
    }
    for (index, solution) in solutions.iter().enumerate() {
        if let Some(mut cex) = check_compact_solution(index, solution, &main_graph, true, None) {
            return if reconstruct_concrete_lasso(
                tool,
                group,
                stabilizer,
                aqg,
                &node_of_fp,
                &mut cex,
            )? {
                Ok(Some(Some(cex)))
            } else {
                Ok(None)
            };
        }
    }
    Ok(Some(None))
}

fn record_dup(graph: &mut CompactBehaviorGraph, step: &crate::checker::liveness::PreparedLiveStep) {
    graph.record_step(CompactStep {
        current_fp: step.current_fp,
        state_bits: &step.state_bits,
        target_fps: &step.target_fps,
        per_solution_actions: &step.per_solution_actions,
        per_solution_consistent: &step.per_solution_consistent,
        generation: &step.generation,
        has_dup_fp: true,
    });
}

fn reconstruct_concrete_lasso(
    tool: &ToolInner,
    group: &SymGroup,
    stabilizer: &SymStabilizer,
    aqg: &Aqg,
    node_of_fp: &HashMap<u64, (usize, usize)>,
    cex: &mut Counterexample,
) -> VResult<bool> {
    let (aqg_edges, aqg_inits, orbit_reps) = aqg;
    if cex.path.is_empty() {
        return Ok(false);
    }
    let q_nodes: Option<Vec<(usize, usize)>> = cex
        .path
        .iter()
        .map(|fp| node_of_fp.get(fp).copied())
        .collect();
    let Some(q_nodes) = q_nodes else {
        return Ok(false);
    };
    let cyc_idx = cex
        .path
        .iter()
        .position(|&fp| fp == cex.cycle_start)
        .unwrap_or(q_nodes.len() - 1);
    let (o0, c0) = q_nodes[0];
    let Some(&(_, mut g)) = aqg_inits
        .iter()
        .find(|&&(oi, gi)| oi == o0 && stabilizer.coset_of[gi] == c0)
    else {
        return Ok(false);
    };
    let mut conc_states: Vec<Arc<StateMut>> = Vec::new();
    let mut conc_fps: Vec<u64> = Vec::new();
    let mut cur_o = o0;
    let first_st = permute_state(&orbit_reps[cur_o], &group.perms[g])?;
    conc_fps.push(tool.raw_state_fingerprint(&first_st)?);
    conc_states.push(first_st);

    let pick_gamma = |src_o: usize, cur_g: usize, dst_o: usize, dst_c: usize| -> Option<usize> {
        if src_o == dst_o && stabilizer.coset_of[cur_g] == dst_c {
            return Some(cur_g);
        }
        for &(eo, gamma) in &aqg_edges[src_o] {
            if eo == dst_o {
                let gn = group.mul[gamma][cur_g];
                if stabilizer.coset_of[gn] == dst_c {
                    return Some(gn);
                }
            }
        }
        None
    };

    for &(no, nc) in &q_nodes[1..=cyc_idx] {
        let Some(gn) = pick_gamma(cur_o, g, no, nc) else {
            return Ok(false);
        };
        cur_o = no;
        g = gn;
        let st = permute_state(&orbit_reps[cur_o], &group.perms[g])?;
        conc_fps.push(tool.raw_state_fingerprint(&st)?);
        conc_states.push(st);
    }
    let cycle_tail = &q_nodes[cyc_idx..];
    let mut seen_cyc: HashMap<(usize, usize), usize> = HashMap::new();
    seen_cyc.insert((cur_o, g), conc_fps.len() - 1);
    let max_unroll = stabilizer.subgroup.len().max(1) + 1;
    let mut found_loop = None;
    'outer: for _ in 0..max_unroll {
        for &(no, nc) in cycle_tail
            .iter()
            .skip(1)
            .chain(std::iter::once(&cycle_tail[0]))
        {
            let Some(gn) = pick_gamma(cur_o, g, no, nc) else {
                return Ok(false);
            };
            cur_o = no;
            g = gn;
            let st = permute_state(&orbit_reps[cur_o], &group.perms[g])?;
            let fp = tool.raw_state_fingerprint(&st)?;
            if let Some(&prev_pos) = seen_cyc.get(&(cur_o, g)) {
                found_loop = Some(prev_pos);
                break 'outer;
            }
            seen_cyc.insert((cur_o, g), conc_fps.len());
            conc_fps.push(fp);
            conc_states.push(st);
        }
    }
    let Some(loop_pos) = found_loop else {
        return Ok(false);
    };
    cex.cycle_start = conc_fps[loop_pos];
    cex.cycle_position = loop_pos + 1;
    cex.path = conc_fps;
    cex.concrete_states = Some(conc_states);
    cex.stuttering = cex.path.len() == loop_pos + 1;
    Ok(true)
}
