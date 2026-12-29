use std::collections::HashSet;

use tla_eval::lock::lock;
use tla_eval::opcode::{
    op_code, OPCODE_BE, OPCODE_BF, OPCODE_CL, OPCODE_DL, OPCODE_LAND, OPCODE_LOR, OPCODE_NOP,
    OPCODE_SF, OPCODE_TUP, OPCODE_WF,
};
use tla_eval::tool::ToolInner;
use tla_sema::ast::{USER_DEFINED_OP_KIND, VARIABLE_DECL_KIND};
use tla_sema::graph::{Data, Nid, OpAppl};

struct NextClause {
    binders: Vec<(Nid, Nid)>,
    body: Nid,
}

pub(super) fn is_statically_machine_closed(tool: &ToolInner) -> bool {
    let (next_pred, next_subscript, next_sub_vars, same_substs_empty, temporals) = {
        let spec = lock(&tool.spec);
        if spec.temporals.is_empty()
            || spec.next_subscript_vars.is_empty()
            || !spec.model_constraints.is_empty()
            || !spec.action_constraints.is_empty()
            || !spec.config.view.is_empty()
            || !spec.config.symmetry.is_empty()
        {
            return false;
        }
        let Some(next) = spec.next_pred.clone() else {
            return false;
        };
        if !next.con.is_empty() {
            return false;
        }
        if spec
            .temporals
            .iter()
            .any(|(action, _)| !action.con.is_empty() || action.substs != next.substs)
        {
            return false;
        }
        let temps: Vec<Nid> = spec.temporals.iter().map(|(a, _)| a.pred).collect();
        (
            next.pred,
            spec.next_subscript,
            spec.next_subscript_vars.clone(),
            next.substs.is_empty(),
            temps,
        )
    };
    let mut clauses = Vec::new();
    let mut visited = HashSet::new();
    if !collect_next_clauses(tool, next_pred, &[], &mut visited, &mut clauses) || clauses.is_empty()
    {
        return false;
    }
    temporals.into_iter().all(|node| {
        check_temporal(
            tool,
            node,
            &[],
            &clauses,
            next_subscript,
            &next_sub_vars,
            same_substs_empty,
            &mut visited,
        )
    })
}

fn single_binders(tool: &ToolInner, appl: &OpAppl) -> Option<Vec<(Nid, Nid)>> {
    if appl.unbounded_bound_symbols.is_some() {
        return None;
    }
    if let Some(tuple_ors) = &appl.tuple_ors {
        if tuple_ors.iter().any(|&flag| flag) {
            return None;
        }
    }
    let groups = appl.bounded_bound_symbols.as_ref()?;
    if groups.is_empty() || groups.len() != appl.ranges.len() {
        return None;
    }
    let mut out = Vec::new();
    for (syms, &range) in groups.iter().zip(&appl.ranges) {
        if syms.is_empty() {
            return None;
        }
        for &sym in syms {
            if !matches!(tool.sema.node(sym).data, Data::FormalParam(_)) {
                return None;
            }
            out.push((sym, range));
        }
    }
    Some(out)
}

fn collect_next_clauses(
    tool: &ToolInner,
    node: Nid,
    binders: &[(Nid, Nid)],
    visited: &mut HashSet<Nid>,
    out: &mut Vec<NextClause>,
) -> bool {
    if node.is_null() {
        return false;
    }
    match &tool.sema.node(node).data {
        Data::Label(label) => collect_next_clauses(tool, label.body, binders, visited, out),
        Data::OpAppl(appl) => {
            let opcode = op_code(&tool.sema.name(appl.operator));
            match opcode {
                OPCODE_NOP | OPCODE_CL if appl.operands.len() == 1 => {
                    collect_next_clauses(tool, appl.operands[0], binders, visited, out)
                }
                OPCODE_DL | OPCODE_LOR => appl
                    .operands
                    .iter()
                    .all(|&arg| collect_next_clauses(tool, arg, binders, visited, out)),
                OPCODE_BE if appl.operands.len() == 1 => {
                    let Some(added) = single_binders(tool, appl) else {
                        out.push(NextClause {
                            binders: binders.to_vec(),
                            body: node,
                        });
                        return true;
                    };
                    let mut next_binders = binders.to_vec();
                    next_binders.extend(added);
                    collect_next_clauses(tool, appl.operands[0], &next_binders, visited, out)
                }
                0 if appl.operands.is_empty()
                    && tool.sema.kind(appl.operator) == USER_DEFINED_OP_KIND =>
                {
                    let def = appl.operator;
                    out.push(NextClause {
                        binders: binders.to_vec(),
                        body: node,
                    });
                    if visited.insert(def) {
                        let body = tool.sema.op_def(def).body;
                        let _ = collect_next_clauses(tool, body, binders, visited, out);
                        visited.remove(&def);
                    }
                    true
                }
                _ => {
                    out.push(NextClause {
                        binders: binders.to_vec(),
                        body: node,
                    });
                    true
                }
            }
        }
        _ => {
            out.push(NextClause {
                binders: binders.to_vec(),
                body: node,
            });
            true
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn check_temporal(
    tool: &ToolInner,
    node: Nid,
    env: &[(Nid, Nid)],
    clauses: &[NextClause],
    next_subscript: Option<Nid>,
    next_sub_vars: &[Nid],
    same_substs_empty: bool,
    visited: &mut HashSet<Nid>,
) -> bool {
    if node.is_null() {
        return false;
    }
    match &tool.sema.node(node).data {
        Data::Label(label) => check_temporal(
            tool,
            label.body,
            env,
            clauses,
            next_subscript,
            next_sub_vars,
            same_substs_empty,
            visited,
        ),
        Data::OpAppl(appl) => {
            let opcode = op_code(&tool.sema.name(appl.operator));
            match opcode {
                OPCODE_NOP if appl.operands.len() == 1 => check_temporal(
                    tool,
                    appl.operands[0],
                    env,
                    clauses,
                    next_subscript,
                    next_sub_vars,
                    same_substs_empty,
                    visited,
                ),
                OPCODE_CL | OPCODE_LAND => appl.operands.iter().all(|&arg| {
                    check_temporal(
                        tool,
                        arg,
                        env,
                        clauses,
                        next_subscript,
                        next_sub_vars,
                        same_substs_empty,
                        visited,
                    )
                }),
                OPCODE_BF if appl.operands.len() == 1 => {
                    let Some(added) = single_binders(tool, appl) else {
                        return false;
                    };
                    let mut next_env = env.to_vec();
                    next_env.extend(added);
                    check_temporal(
                        tool,
                        appl.operands[0],
                        &next_env,
                        clauses,
                        next_subscript,
                        next_sub_vars,
                        same_substs_empty,
                        visited,
                    )
                }
                OPCODE_WF | OPCODE_SF if appl.operands.len() == 2 => {
                    let sub_ok = next_subscript
                        .is_some_and(|ns| expr_eq(tool, appl.operands[0], ns, &[]))
                        || (same_substs_empty && {
                            let mut sub_vars = Vec::new();
                            let mut sub_seen = HashSet::new();
                            collect_var_subscript(
                                tool,
                                appl.operands[0],
                                &mut sub_seen,
                                &mut sub_vars,
                            ) && !sub_vars.is_empty()
                                && sub_vars.iter().all(|v| next_sub_vars.contains(v))
                        });
                    if !sub_ok {
                        return false;
                    }
                    action_implies_next(tool, appl.operands[1], env, clauses, visited)
                }
                0 if appl.operands.is_empty()
                    && tool.sema.kind(appl.operator) == USER_DEFINED_OP_KIND =>
                {
                    let def = appl.operator;
                    if !visited.insert(def) {
                        return false;
                    }
                    let ok = check_temporal(
                        tool,
                        tool.sema.op_def(def).body,
                        env,
                        clauses,
                        next_subscript,
                        next_sub_vars,
                        same_substs_empty,
                        visited,
                    );
                    visited.remove(&def);
                    ok
                }
                _ => false,
            }
        }
        _ => false,
    }
}

fn collect_var_subscript(
    tool: &ToolInner,
    node: Nid,
    visited: &mut HashSet<Nid>,
    out: &mut Vec<Nid>,
) -> bool {
    if node.is_null() {
        return false;
    }
    match &tool.sema.node(node).data {
        Data::Label(label) => collect_var_subscript(tool, label.body, visited, out),
        Data::OpAppl(appl) => {
            let opcode = op_code(&tool.sema.name(appl.operator));
            if opcode == OPCODE_TUP {
                return appl
                    .operands
                    .iter()
                    .all(|&arg| collect_var_subscript(tool, arg, visited, out));
            }
            if opcode == OPCODE_NOP && appl.operands.len() == 1 {
                return collect_var_subscript(tool, appl.operands[0], visited, out);
            }
            if opcode == 0 && appl.operands.is_empty() {
                let kind = tool.sema.kind(appl.operator);
                if kind == VARIABLE_DECL_KIND {
                    out.push(appl.operator);
                    return true;
                }
                if kind == USER_DEFINED_OP_KIND {
                    let def = appl.operator;
                    if !visited.insert(def) {
                        return false;
                    }
                    let ok = collect_var_subscript(tool, tool.sema.op_def(def).body, visited, out);
                    visited.remove(&def);
                    return ok;
                }
            }
            false
        }
        _ => false,
    }
}

fn action_implies_next(
    tool: &ToolInner,
    node: Nid,
    env: &[(Nid, Nid)],
    clauses: &[NextClause],
    visited: &mut HashSet<Nid>,
) -> bool {
    if node.is_null() {
        return false;
    }
    if matches_any_clause(tool, node, env, clauses) {
        return true;
    }
    match &tool.sema.node(node).data {
        Data::Label(label) => action_implies_next(tool, label.body, env, clauses, visited),
        Data::OpAppl(appl) => {
            let opcode = op_code(&tool.sema.name(appl.operator));
            match opcode {
                OPCODE_NOP | OPCODE_CL if appl.operands.len() == 1 => {
                    action_implies_next(tool, appl.operands[0], env, clauses, visited)
                }
                OPCODE_DL | OPCODE_LOR => appl
                    .operands
                    .iter()
                    .all(|&arg| action_implies_next(tool, arg, env, clauses, visited)),
                OPCODE_BE if appl.operands.len() == 1 => {
                    let Some(added) = single_binders(tool, appl) else {
                        return false;
                    };
                    let mut next_env = env.to_vec();
                    next_env.extend(added);
                    action_implies_next(tool, appl.operands[0], &next_env, clauses, visited)
                }
                0 if appl.operands.is_empty()
                    && tool.sema.kind(appl.operator) == USER_DEFINED_OP_KIND =>
                {
                    let def = appl.operator;
                    if !visited.insert(def) {
                        return false;
                    }
                    let ok = action_implies_next(
                        tool,
                        tool.sema.op_def(def).body,
                        env,
                        clauses,
                        visited,
                    );
                    visited.remove(&def);
                    ok
                }
                _ => false,
            }
        }
        _ => false,
    }
}

fn matches_any_clause(
    tool: &ToolInner,
    action: Nid,
    env: &[(Nid, Nid)],
    clauses: &[NextClause],
) -> bool {
    let mut used = vec![false; env.len()];
    let mut renaming = Vec::new();
    clauses.iter().any(|clause| {
        if clause.binders.len() > env.len() {
            return false;
        }
        used.fill(false);
        renaming.clear();
        match_clause_binders(tool, action, env, clause, 0, &mut used, &mut renaming)
    })
}

fn match_clause_binders(
    tool: &ToolInner,
    action: Nid,
    env: &[(Nid, Nid)],
    clause: &NextClause,
    idx: usize,
    used: &mut [bool],
    renaming: &mut Vec<(Nid, Nid)>,
) -> bool {
    if idx == clause.binders.len() {
        return expr_eq(tool, action, clause.body, renaming);
    }
    let (clause_var, clause_range) = clause.binders[idx];
    for (env_idx, &(env_var, env_range)) in env.iter().enumerate() {
        if used[env_idx] {
            continue;
        }
        if expr_eq(tool, env_range, clause_range, renaming) {
            used[env_idx] = true;
            renaming.push((clause_var, env_var));
            let ok = match_clause_binders(tool, action, env, clause, idx + 1, used, renaming);
            renaming.pop();
            used[env_idx] = false;
            if ok {
                return true;
            }
        }
    }
    false
}

fn map_nid(nid: Nid, renaming: &[(Nid, Nid)]) -> Option<Nid> {
    renaming
        .iter()
        .rev()
        .find(|&&(from, _)| from == nid)
        .map(|&(_, to)| to)
}

fn is_mapped_target(nid: Nid, renaming: &[(Nid, Nid)]) -> bool {
    renaming.iter().any(|&(_, to)| to == nid)
}

fn sym_eq(a: Nid, b: Nid, renaming: &[(Nid, Nid)]) -> bool {
    match map_nid(b, renaming) {
        Some(expected) => a == expected,
        None => a == b && !is_mapped_target(a, renaming),
    }
}

fn expr_eq(tool: &ToolInner, a: Nid, b: Nid, renaming: &[(Nid, Nid)]) -> bool {
    let a = unwrap_node(tool, a);
    let b = unwrap_node(tool, b);
    if a.is_null() || b.is_null() {
        return a == b;
    }
    match (&tool.sema.node(a).data, &tool.sema.node(b).data) {
        (Data::Numeral(na), Data::Numeral(nb)) => na.value == nb.value && na.big == nb.big,
        (Data::Decimal(da), Data::Decimal(db)) => {
            da.mantissa == db.mantissa && da.exponent == db.exponent && da.big == db.big
        }
        (Data::Str { value: sa }, Data::Str { value: sb }) => sa == sb,
        (Data::OpArg(oa), Data::OpArg(ob)) => sym_eq(oa.op, ob.op, renaming),
        (Data::OpAppl(aa), Data::OpAppl(ab)) => {
            if !sym_eq(aa.operator, ab.operator, renaming)
                || aa.operands.len() != ab.operands.len()
                || aa.ranges.len() != ab.ranges.len()
                || aa.tuple_ors != ab.tuple_ors
                || aa.unbounded_bound_symbols.is_some()
                || ab.unbounded_bound_symbols.is_some()
            {
                return false;
            }
            if !aa
                .ranges
                .iter()
                .zip(&ab.ranges)
                .all(|(&ra, &rb)| expr_eq(tool, ra, rb, renaming))
            {
                return false;
            }
            let mut inner = renaming.to_vec();
            match (&aa.bounded_bound_symbols, &ab.bounded_bound_symbols) {
                (None, None) => {}
                (Some(ga), Some(gb)) if ga.len() == gb.len() => {
                    for (sa, sb) in ga.iter().zip(gb) {
                        if sa.len() != sb.len() {
                            return false;
                        }
                        for (&va, &vb) in sa.iter().zip(sb) {
                            inner.push((vb, va));
                        }
                    }
                }
                _ => return false,
            }
            aa.operands
                .iter()
                .zip(&ab.operands)
                .all(|(&oa, &ob)| expr_eq(tool, oa, ob, &inner))
        }
        _ => false,
    }
}

fn unwrap_node(tool: &ToolInner, mut node: Nid) -> Nid {
    loop {
        if node.is_null() {
            return node;
        }
        match &tool.sema.node(node).data {
            Data::Label(label) => node = label.body,
            Data::OpAppl(appl)
                if appl.operands.len() == 1
                    && op_code(&tool.sema.name(appl.operator)) == OPCODE_NOP =>
            {
                node = appl.operands[0];
            }
            _ => return node,
        }
    }
}
