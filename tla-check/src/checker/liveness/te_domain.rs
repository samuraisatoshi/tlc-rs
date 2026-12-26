use std::collections::HashSet;
use std::sync::Arc;

use tla_eval::context::Context;
use tla_eval::opcode::*;
use tla_eval::state::{State, StateMut};
use tla_eval::tool::ToolInner;
use tla_msg::ec;
use tla_sema::graph::{Data, Nid};
use tla_value::error::{fail, fail_params, VResult, ValueError};
use tla_value::Value;

use crate::liveness::temporal_exists::{reachable_states, WitnessGraph};

use super::te_ast::{
    is_hidden_ref, is_primed_hidden, refs_any_hidden, resolve_op_with_args,
    subscript_preserves_hidden, subst_context,
};
use super::te_extract::TeObligation;

const MAX_DOMAIN_TUPLES: usize = 512;

#[derive(Clone)]
pub(super) enum DomainAtom {
    Set {
        expr: Nid,
        con: Context,
        guards: Vec<(Nid, Context)>,
    },
    Singleton {
        expr: Nid,
        con: Context,
        guards: Vec<(Nid, Context)>,
    },
}

#[derive(Clone)]
pub(super) enum DomainSpec {
    AlwaysSets(Vec<(Nid, Context)>),
    InitAndNext {
        init_sets: Vec<DomainAtom>,
        next_sets: Vec<DomainAtom>,
    },
}

pub(super) fn certify_domains(tool: &ToolInner, ob: &TeObligation) -> VResult<Vec<DomainSpec>> {
    let hidden_set: HashSet<Nid> = ob.hidden_vars.iter().copied().collect();
    let mut specs = Vec::with_capacity(ob.hidden_vars.len());
    for &h in &ob.hidden_vars {
        let mut always_sets = Vec::new();
        for &(pred, ref pcon) in &ob.always_state_preds {
            collect_state_sets(tool, pred, pcon, h, &hidden_set, &mut always_sets, 0);
        }
        if !always_sets.is_empty() {
            specs.push(DomainSpec::AlwaysSets(always_sets));
            continue;
        }
        let mut init_sets = Vec::new();
        for &(pred, ref pcon) in &ob.init_preds {
            collect_init_atoms(tool, pred, pcon, h, &hidden_set, &mut init_sets, &[], 0);
        }
        let mut next_sets = None;
        for &(pred, ref pcon) in &ob.always_action_preds {
            if let Some(atoms) = extract_next_atoms(tool, pred, pcon, h, &hidden_set, &[], 0) {
                next_sets = Some(atoms);
                break;
            }
        }
        match (init_sets.is_empty(), next_sets) {
            (false, Some(next_atoms)) => specs.push(DomainSpec::InitAndNext {
                init_sets,
                next_sets: next_atoms,
            }),
            _ => {
                return fail_params(
                    ec::TLC_LIVE_CANNOT_HANDLE_FORMULA,
                    &[format!(
                        "uncertified hidden variable domain for {}",
                        tool.sema.name(h)
                    )],
                );
            }
        }
    }
    Ok(specs)
}

fn sibling_guards(
    tool: &ToolInner,
    operands: &[Nid],
    skip: usize,
    con: &Context,
    hidden: &HashSet<Nid>,
    base: &[(Nid, Context)],
) -> Vec<(Nid, Context)> {
    let mut out = base.to_vec();
    for (j, &sib) in operands.iter().enumerate() {
        if j != skip && !refs_any_hidden(tool, sib, con, hidden, &mut HashSet::new(), 0) {
            out.push((sib, con.clone()));
        }
    }
    out
}

fn collect_state_sets(
    tool: &ToolInner,
    node: Nid,
    con: &Context,
    h: Nid,
    hidden: &HashSet<Nid>,
    out: &mut Vec<(Nid, Context)>,
    depth: usize,
) {
    if depth > 64 {
        return;
    }
    match &tool.sema.node(node).data {
        Data::Label(lb) => collect_state_sets(tool, lb.body, con, h, hidden, out, depth + 1),
        Data::LetIn(li) => collect_state_sets(tool, li.body, con, h, hidden, out, depth + 1),
        Data::SubstIn(_) | Data::ApSubstIn(_) => {
            let (body, con1) = subst_context(tool, node, con);
            collect_state_sets(tool, body, &con1, h, hidden, out, depth + 1);
        }
        Data::OpAppl(appl) => {
            let (opcode, expanded) = resolve_op_with_args(tool, node, con);
            if let Some((body, con1)) = expanded {
                collect_state_sets(tool, body, &con1, h, hidden, out, depth + 1);
                return;
            }
            match opcode {
                OPCODE_CL | OPCODE_LAND | OPCODE_NOP => {
                    for &arg in &appl.operands {
                        collect_state_sets(tool, arg, con, h, hidden, out, depth + 1);
                    }
                }
                OPCODE_IN
                    if appl.operands.len() == 2
                        && is_hidden_ref(tool, appl.operands[0], con, h, 0) =>
                {
                    let mut seen = HashSet::new();
                    if !refs_any_hidden(tool, appl.operands[1], con, hidden, &mut seen, 0) {
                        out.push((appl.operands[1], con.clone()));
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_init_atoms(
    tool: &ToolInner,
    node: Nid,
    con: &Context,
    h: Nid,
    hidden: &HashSet<Nid>,
    out: &mut Vec<DomainAtom>,
    guards: &[(Nid, Context)],
    depth: usize,
) {
    if depth > 64 {
        return;
    }
    match &tool.sema.node(node).data {
        Data::Label(lb) => {
            collect_init_atoms(tool, lb.body, con, h, hidden, out, guards, depth + 1)
        }
        Data::LetIn(li) => {
            collect_init_atoms(tool, li.body, con, h, hidden, out, guards, depth + 1)
        }
        Data::SubstIn(_) | Data::ApSubstIn(_) => {
            let (body, con1) = subst_context(tool, node, con);
            collect_init_atoms(tool, body, &con1, h, hidden, out, guards, depth + 1);
        }
        Data::OpAppl(appl) => {
            let (opcode, expanded) = resolve_op_with_args(tool, node, con);
            if let Some((body, con1)) = expanded {
                collect_init_atoms(tool, body, &con1, h, hidden, out, guards, depth + 1);
                return;
            }
            match opcode {
                OPCODE_NOP => {
                    collect_init_atoms(
                        tool,
                        appl.operands[0],
                        con,
                        h,
                        hidden,
                        out,
                        guards,
                        depth + 1,
                    );
                }
                OPCODE_CL | OPCODE_LAND => {
                    for (idx, &arg) in appl.operands.iter().enumerate() {
                        let next_guards =
                            sibling_guards(tool, &appl.operands, idx, con, hidden, guards);
                        collect_init_atoms(tool, arg, con, h, hidden, out, &next_guards, depth + 1);
                    }
                }
                OPCODE_IN
                    if appl.operands.len() == 2
                        && is_hidden_ref(tool, appl.operands[0], con, h, 0) =>
                {
                    let mut seen = HashSet::new();
                    if !refs_any_hidden(tool, appl.operands[1], con, hidden, &mut seen, 0) {
                        out.push(DomainAtom::Set {
                            expr: appl.operands[1],
                            con: con.clone(),
                            guards: guards.to_vec(),
                        });
                    }
                }
                OPCODE_EQ if appl.operands.len() == 2 => {
                    let rhs = if is_hidden_ref(tool, appl.operands[0], con, h, 0) {
                        Some(appl.operands[1])
                    } else if is_hidden_ref(tool, appl.operands[1], con, h, 0) {
                        Some(appl.operands[0])
                    } else {
                        None
                    };
                    if let Some(expr) = rhs {
                        let mut seen = HashSet::new();
                        if !refs_any_hidden(tool, expr, con, hidden, &mut seen, 0) {
                            out.push(DomainAtom::Singleton {
                                expr,
                                con: con.clone(),
                                guards: guards.to_vec(),
                            });
                        }
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn extract_next_atoms(
    tool: &ToolInner,
    node: Nid,
    con: &Context,
    h: Nid,
    hidden: &HashSet<Nid>,
    guards: &[(Nid, Context)],
    depth: usize,
) -> Option<Vec<DomainAtom>> {
    if depth > 64 {
        return None;
    }
    match &tool.sema.node(node).data {
        Data::Label(lb) => extract_next_atoms(tool, lb.body, con, h, hidden, guards, depth + 1),
        Data::LetIn(li) => extract_next_atoms(tool, li.body, con, h, hidden, guards, depth + 1),
        Data::SubstIn(_) | Data::ApSubstIn(_) => {
            let (body, con1) = subst_context(tool, node, con);
            extract_next_atoms(tool, body, &con1, h, hidden, guards, depth + 1)
        }
        Data::OpAppl(appl) => {
            let (opcode, expanded) = resolve_op_with_args(tool, node, con);
            if let Some((body, con1)) = expanded {
                return extract_next_atoms(tool, body, &con1, h, hidden, guards, depth + 1);
            }
            match opcode {
                OPCODE_NOP => {
                    extract_next_atoms(tool, appl.operands[0], con, h, hidden, guards, depth + 1)
                }
                OPCODE_CL | OPCODE_LAND => {
                    let mut collected = Vec::new();
                    let mut ok = false;
                    for (idx, &arg) in appl.operands.iter().enumerate() {
                        let next_guards =
                            sibling_guards(tool, &appl.operands, idx, con, hidden, guards);
                        if let Some(atoms) =
                            extract_next_atoms(tool, arg, con, h, hidden, &next_guards, depth + 1)
                        {
                            ok = true;
                            collected.extend(atoms);
                        }
                    }
                    ok.then_some(collected)
                }
                OPCODE_DL | OPCODE_LOR => {
                    if appl.operands.is_empty() {
                        return None;
                    }
                    let mut collected = Vec::new();
                    for &arg in &appl.operands {
                        let atoms =
                            extract_next_atoms(tool, arg, con, h, hidden, guards, depth + 1)?;
                        collected.extend(atoms);
                    }
                    Some(collected)
                }
                OPCODE_SA if appl.operands.len() == 2 => {
                    let act_atoms = extract_next_atoms(
                        tool,
                        appl.operands[0],
                        con,
                        h,
                        hidden,
                        guards,
                        depth + 1,
                    )?;
                    subscript_preserves_hidden(tool, appl.operands[1], con, h, 0)
                        .then_some(act_atoms)
                }
                OPCODE_UNCHANGED if appl.operands.len() == 1 => {
                    subscript_preserves_hidden(tool, appl.operands[0], con, h, 0)
                        .then_some(Vec::new())
                }
                OPCODE_IN
                    if appl.operands.len() == 2
                        && is_primed_hidden(tool, appl.operands[0], con, h, 0) =>
                {
                    let mut seen = HashSet::new();
                    (!refs_any_hidden(tool, appl.operands[1], con, hidden, &mut seen, 0)).then_some(
                        vec![DomainAtom::Set {
                            expr: appl.operands[1],
                            con: con.clone(),
                            guards: guards.to_vec(),
                        }],
                    )
                }
                OPCODE_EQ if appl.operands.len() == 2 => {
                    let rhs = if is_primed_hidden(tool, appl.operands[0], con, h, 0) {
                        Some(appl.operands[1])
                    } else if is_primed_hidden(tool, appl.operands[1], con, h, 0) {
                        Some(appl.operands[0])
                    } else {
                        None
                    }?;
                    if is_hidden_ref(tool, rhs, con, h, 0) {
                        return Some(Vec::new());
                    }
                    let mut seen = HashSet::new();
                    (!refs_any_hidden(tool, rhs, con, hidden, &mut seen, 0)).then_some(vec![
                        DomainAtom::Singleton {
                            expr: rhs,
                            con: con.clone(),
                            guards: guards.to_vec(),
                        },
                    ])
                }
                _ => None,
            }
        }
        _ => None,
    }
}

fn push_unique(values: &mut Vec<Value>, val: Value) -> VResult<()> {
    for existing in values.iter() {
        if existing.equals(&val)? {
            return Ok(());
        }
    }
    values.push(val);
    Ok(())
}

fn eval_set_into(
    tool: &ToolInner,
    expr: Nid,
    con: &Context,
    s0: &State,
    s1: Option<&State>,
    out: &mut Vec<Value>,
) -> VResult<()> {
    let val = tool.eval(expr, con, s0, s1, eval_control::CLEAR)?;
    let Some(mut iter) = val.elements()? else {
        return fail_params(
            ec::TLC_EXPECTED_VALUE,
            &["set".to_string(), tool.node_text(expr)],
        );
    };
    while let Some(elem) = iter.next_element()? {
        push_unique(out, elem)?;
    }
    Ok(())
}

fn eval_atom_into(
    tool: &ToolInner,
    atom: &DomainAtom,
    s0: &State,
    s1: Option<&State>,
    out: &mut Vec<Value>,
) -> VResult<()> {
    let (expr, con, guards, is_set) = match atom {
        DomainAtom::Set { expr, con, guards } => (*expr, con, guards, true),
        DomainAtom::Singleton { expr, con, guards } => (*expr, con, guards, false),
    };
    if !eval_bool_preds(tool, guards, s0, s1)? {
        return Ok(());
    }
    if is_set {
        eval_set_into(tool, expr, con, s0, s1, out)
    } else {
        let v = tool.eval(expr, con, s0, s1, eval_control::CLEAR)?;
        push_unique(out, v)
    }
}

pub(super) fn eval_bool_preds(
    tool: &ToolInner,
    preds: &[(Nid, Context)],
    s0: &State,
    s1: Option<&State>,
) -> VResult<bool> {
    for &(expr, ref con) in preds {
        match tool.eval(expr, con, s0, s1, eval_control::CLEAR)? {
            Value::Bool(true) => {}
            Value::Bool(false) => return Ok(false),
            _ => {
                return fail_params(
                    ec::TLC_EXPECTED_VALUE,
                    &["boolean".to_string(), tool.node_text(expr)],
                );
            }
        }
    }
    Ok(true)
}

pub(super) fn build_var_domains(
    tool: &ToolInner,
    ob: &TeObligation,
    graph: &WitnessGraph,
    concrete: &[Arc<StateMut>],
) -> VResult<Vec<Vec<Value>>> {
    let reach = reachable_states(graph);
    let mut domains = Vec::with_capacity(ob.domains.len());
    for spec in &ob.domains {
        let mut vals = Vec::new();
        match spec {
            DomainSpec::AlwaysSets(sets) => {
                for (u, state) in concrete.iter().enumerate() {
                    if !reach[u] {
                        continue;
                    }
                    let s0 = State::Mut(Arc::clone(state));
                    for &(expr, ref con) in sets {
                        eval_set_into(tool, expr, con, &s0, None, &mut vals)?;
                    }
                }
            }
            DomainSpec::InitAndNext {
                init_sets,
                next_sets,
            } => {
                for &u0 in &graph.inits {
                    let s0 = State::Mut(Arc::clone(&concrete[u0]));
                    for atom in init_sets {
                        eval_atom_into(tool, atom, &s0, None, &mut vals)?;
                    }
                }
                for (u, out_edges) in graph.edges.iter().enumerate() {
                    if !reach[u] {
                        continue;
                    }
                    let s0 = State::Mut(Arc::clone(&concrete[u]));
                    for &w in out_edges {
                        let s1 = State::Mut(Arc::clone(&concrete[w]));
                        for atom in next_sets {
                            eval_atom_into(tool, atom, &s0, Some(&s1), &mut vals)?;
                        }
                    }
                }
            }
        }
        domains.push(vals);
    }
    Ok(domains)
}

pub(super) fn cartesian_tuples(domains: &[Vec<Value>]) -> VResult<Vec<Vec<Value>>> {
    if domains.iter().any(Vec::is_empty) {
        return Ok(Vec::new());
    }
    let mut total = 1usize;
    for dom in domains {
        total = total
            .checked_mul(dom.len())
            .ok_or_else(|| ValueError::fail("hidden witness domain tuple count overflow"))?;
        if total > MAX_DOMAIN_TUPLES {
            return fail(format!(
                "Hidden witness domain product ({total}) exceeds limit ({MAX_DOMAIN_TUPLES})."
            ));
        }
    }
    let mut out = vec![Vec::with_capacity(domains.len())];
    for dom in domains {
        let mut next = Vec::with_capacity(out.len() * dom.len());
        for prefix in &out {
            for val in dom {
                let mut tuple = prefix.clone();
                tuple.push(val.clone());
                next.push(tuple);
            }
        }
        out = next;
    }
    Ok(out)
}
