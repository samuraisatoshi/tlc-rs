use std::collections::{BTreeMap, BTreeSet};

use crate::ast::{OP_BE, OP_DL, OP_ITE, OP_SF, OP_UE, OP_WF};
use crate::directives::Directive;
use crate::graph::{Data, Nid};
use crate::history_walk::{
    collect_conjuncts, collect_ops, is_std_def, is_total_init_assign, is_total_next_update,
    op_name, resolve_init_next, scan_refs, unwrap_def_step, unwrap_node, Env, MAX_DEPTH,
};
use crate::sema::Sema;
use tla_syntax::config::ModelConfig;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryViolation {
    pub code: &'static str,
    pub symbol: String,
    pub detail: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DirectiveCheckReport {
    pub history_vars: Vec<String>,
    pub violations: Vec<HistoryViolation>,
}

pub fn check_directives_and_history(
    sema: &mut Sema,
    root_mod: Nid,
    config: Option<&ModelConfig>,
    directives: &[Directive],
) -> DirectiveCheckReport {
    let mut vars_by_name = BTreeMap::new();
    for vid in sema.variable_decls(root_mod) {
        vars_by_name.insert(sema.name(vid).to_string(), vid);
    }
    let mut consts_by_name = BTreeMap::new();
    for cid in sema.constant_decls(root_mod) {
        consts_by_name.insert(sema.name(cid).to_string(), cid);
    }
    let mut ops_by_name = BTreeMap::new();
    let mut seen_mods = BTreeSet::new();
    collect_ops(sema, root_mod, &mut seen_mods, &mut ops_by_name);

    let env = Env {
        sema: &*sema,
        vars_by_name,
        consts_by_name,
        ops_by_name,
    };

    let mut report = DirectiveCheckReport::default();
    let mut history_seen = BTreeSet::new();

    for dir in directives {
        match dir {
            Directive::RoleHistory { var, .. } => {
                if !history_seen.insert(var.clone()) {
                    continue;
                }
                let Some(&h_id) = env.vars_by_name.get(var) else {
                    report.violations.push(HistoryViolation {
                        code: "HISTORY_UNDECLARED_VAR",
                        symbol: var.clone(),
                        detail: format!("variable '{var}' is not declared in VARIABLES"),
                    });
                    continue;
                };
                report.history_vars.push(var.clone());
                check_single_history_var(&env, h_id, var, config, &mut report.violations);
            }
            Directive::Mitigates { property, .. } => {
                let in_cfg = config.is_some_and(|c| {
                    c.invariants.iter().any(|x| x == property)
                        || c.properties.iter().any(|x| x == property)
                });
                if !in_cfg && !env.ops_by_name.contains_key(property) {
                    report.violations.push(HistoryViolation {
                        code: "DIRECTIVE_UNKNOWN_TARGET",
                        symbol: property.clone(),
                        detail: format!("@mitigates target '{property}' does not exist"),
                    });
                }
            }
            Directive::Seam { action, .. } => {
                if !env.ops_by_name.contains_key(action) {
                    report.violations.push(HistoryViolation {
                        code: "DIRECTIVE_UNKNOWN_TARGET",
                        symbol: action.clone(),
                        detail: format!("@seam action '{action}' does not exist"),
                    });
                }
            }
            Directive::Domain { target, .. } => {
                let exists = env.vars_by_name.contains_key(target)
                    || env.consts_by_name.contains_key(target)
                    || env.ops_by_name.contains_key(target);
                if !exists {
                    report.violations.push(HistoryViolation {
                        code: "DIRECTIVE_UNKNOWN_TARGET",
                        symbol: target.clone(),
                        detail: format!("@domain target '{target}' does not exist"),
                    });
                }
            }
        }
    }

    report
}

fn check_single_history_var(
    env: &Env<'_>,
    h_id: Nid,
    h_name: &str,
    config: Option<&ModelConfig>,
    out: &mut Vec<HistoryViolation>,
) {
    if let Some(cfg) = config {
        check_meta_clauses(env, h_id, h_name, cfg, out);
    }
    let (init_node, next_node) = resolve_init_next(env, config);
    match init_node {
        Some(init_id) => {
            let mut active = BTreeSet::new();
            check_init_branch(env, init_id, h_id, h_name, &mut active, out);
        }
        None => out.push(HistoryViolation {
            code: "HISTORY_INIT_NOT_TOTAL",
            symbol: h_name.to_string(),
            detail: format!("cannot resolve Init predicate to verify history variable '{h_name}'"),
        }),
    }
    match next_node {
        Some(next_id) => {
            let mut active = BTreeSet::new();
            check_next_branch(env, next_id, h_id, h_name, &mut active, out);
        }
        None => out.push(HistoryViolation {
            code: "HISTORY_PARTIAL_OR_MISSING_ASSIGN",
            symbol: h_name.to_string(),
            detail: format!("cannot resolve Next action to verify history variable '{h_name}'"),
        }),
    }
}

fn check_meta_clauses(
    env: &Env<'_>,
    h_id: Nid,
    h_name: &str,
    cfg: &ModelConfig,
    out: &mut Vec<HistoryViolation>,
) {
    for name in &cfg.constraints {
        flag_if_meta_refs(env, h_id, h_name, name, "CONSTRAINT", out);
    }
    for name in &cfg.action_constraints {
        flag_if_meta_refs(env, h_id, h_name, name, "ACTION_CONSTRAINT", out);
    }
    if !cfg.view.is_empty() {
        flag_if_meta_refs(env, h_id, h_name, &cfg.view, "VIEW", out);
    }
    if !cfg.symmetry.is_empty() {
        flag_if_meta_refs(env, h_id, h_name, &cfg.symmetry, "SYMMETRY", out);
    }
    if !cfg.spec.is_empty() {
        if let Some(&spec_id) = env.ops_by_name.get(&cfg.spec) {
            let mut active = BTreeSet::new();
            scan_fairness(env, spec_id, h_id, h_name, &mut active, out);
        }
    }
    for prop in &cfg.properties {
        if let Some(&prop_id) = env.ops_by_name.get(prop) {
            let mut active = BTreeSet::new();
            scan_fairness(env, prop_id, h_id, h_name, &mut active, out);
        }
    }
}

fn flag_if_meta_refs(
    env: &Env<'_>,
    h_id: Nid,
    h_name: &str,
    op_name_str: &str,
    clause: &str,
    out: &mut Vec<HistoryViolation>,
) {
    let Some(&oid) = env.ops_by_name.get(op_name_str) else {
        return;
    };
    let mut active = BTreeSet::new();
    if scan_refs(env, oid, h_id, false, &mut active, 0).any() {
        out.push(HistoryViolation {
            code: "HISTORY_IN_META_CLAUSE",
            symbol: h_name.to_string(),
            detail: format!("history variable '{h_name}' appears in {clause} '{op_name_str}'"),
        });
    }
}

fn scan_fairness(
    env: &Env<'_>,
    node: Nid,
    h_id: Nid,
    h_name: &str,
    active: &mut BTreeSet<Nid>,
    out: &mut Vec<HistoryViolation>,
) {
    if node.is_null() || active.len() > MAX_DEPTH {
        return;
    }
    match &env.sema.node(node).data {
        Data::OpDef(def) => {
            if !def.body.is_null() && active.insert(node) {
                scan_fairness(env, def.body, h_id, h_name, active, out);
                active.remove(&node);
            }
        }
        Data::LetIn(li) => {
            for &def in &li.op_defs {
                scan_fairness(env, def, h_id, h_name, active, out);
            }
            scan_fairness(env, li.body, h_id, h_name, active, out);
        }
        Data::Label(lb) => scan_fairness(env, lb.body, h_id, h_name, active, out),
        Data::SubstIn(si) | Data::ApSubstIn(si) => {
            scan_fairness(env, si.body, h_id, h_name, active, out);
        }
        Data::OpAppl(appl) => {
            let name = op_name(env.sema, appl.operator).unwrap_or("");
            if matches!(name, OP_WF | OP_SF) {
                for &operand in &appl.operands {
                    let mut ref_active = BTreeSet::new();
                    if scan_refs(env, operand, h_id, false, &mut ref_active, 0).any() {
                        out.push(HistoryViolation {
                            code: "HISTORY_IN_META_CLAUSE",
                            symbol: h_name.to_string(),
                            detail: format!(
                                "history variable '{h_name}' appears in fairness clause {name}"
                            ),
                        });
                    }
                }
                return;
            }
            if !is_std_def(env.sema, appl.operator) {
                scan_fairness(env, appl.operator, h_id, h_name, active, out);
            }
            for &operand in &appl.operands {
                scan_fairness(env, operand, h_id, h_name, active, out);
            }
        }
        _ => {}
    }
}

fn check_init_branch(
    env: &Env<'_>,
    node: Nid,
    h_id: Nid,
    h_name: &str,
    active: &mut BTreeSet<Nid>,
    out: &mut Vec<HistoryViolation>,
) {
    let mut local_added = Vec::new();
    let cur = unwrap_def_step(env.sema, node, active, &mut local_added);
    if !cur.is_null() {
        if let Data::OpAppl(appl) = &env.sema.node(cur).data {
            let name = op_name(env.sema, appl.operator).unwrap_or("");
            if matches!(name, "\\lor" | OP_DL) {
                for &op in &appl.operands {
                    check_init_branch(env, op, h_id, h_name, active, out);
                }
                pop_active(active, local_added);
                return;
            }
            if matches!(name, OP_BE | OP_UE) {
                if let Some(&body) = appl.operands.first() {
                    check_init_branch(env, body, h_id, h_name, active, out);
                }
                pop_active(active, local_added);
                return;
            }
            if name == OP_ITE && appl.operands.len() == 3 {
                let mut ref_active = BTreeSet::new();
                if scan_refs(env, appl.operands[0], h_id, false, &mut ref_active, 0).any() {
                    out.push(HistoryViolation {
                        code: "HISTORY_READ_IN_ORIGINAL",
                        symbol: h_name.to_string(),
                        detail: format!("Init IF condition reads history variable '{h_name}'"),
                    });
                }
                check_init_branch(env, appl.operands[1], h_id, h_name, active, out);
                check_init_branch(env, appl.operands[2], h_id, h_name, active, out);
                pop_active(active, local_added);
                return;
            }
        }
        check_init_conjunction(env, cur, h_id, h_name, out);
    }
    pop_active(active, local_added);
}

fn check_init_conjunction(
    env: &Env<'_>,
    node: Nid,
    h_id: Nid,
    h_name: &str,
    out: &mut Vec<HistoryViolation>,
) {
    let mut conjs = Vec::new();
    collect_conjuncts(env, node, &mut conjs, 0);
    let mut assign_count = 0usize;
    for conj in conjs {
        if is_total_init_assign(env, conj, h_id) {
            assign_count += 1;
            continue;
        }
        let mut ref_active = BTreeSet::new();
        let refs = scan_refs(env, conj, h_id, false, &mut ref_active, 0);
        if refs.primed {
            out.push(HistoryViolation {
                code: "HISTORY_INIT_NOT_TOTAL",
                symbol: h_name.to_string(),
                detail: format!("Init contains invalid primed reference to '{h_name}'"),
            });
        } else if refs.unprimed {
            out.push(HistoryViolation {
                code: "HISTORY_READ_IN_ORIGINAL",
                symbol: h_name.to_string(),
                detail: format!("Init non-assignment conjunct reads history variable '{h_name}'"),
            });
        }
    }
    if assign_count != 1 {
        out.push(HistoryViolation {
            code: "HISTORY_INIT_NOT_TOTAL",
            symbol: h_name.to_string(),
            detail: format!(
                "Init disjunct must assign history variable '{h_name}' exactly once (found {assign_count})"
            ),
        });
    }
}

fn check_next_branch(
    env: &Env<'_>,
    node: Nid,
    h_id: Nid,
    h_name: &str,
    active: &mut BTreeSet<Nid>,
    out: &mut Vec<HistoryViolation>,
) {
    let mut local_added = Vec::new();
    let cur = unwrap_def_step(env.sema, node, active, &mut local_added);
    if !cur.is_null() {
        if let Data::OpAppl(appl) = &env.sema.node(cur).data {
            let name = op_name(env.sema, appl.operator).unwrap_or("");
            if matches!(name, "\\lor" | OP_DL) {
                for &op in &appl.operands {
                    check_next_branch(env, op, h_id, h_name, active, out);
                }
                pop_active(active, local_added);
                return;
            }
            if matches!(name, OP_BE | OP_UE) {
                for &range in &appl.ranges {
                    let mut ref_active = BTreeSet::new();
                    if scan_refs(env, range, h_id, false, &mut ref_active, 0).any() {
                        out.push(HistoryViolation {
                            code: "HISTORY_READ_IN_ORIGINAL",
                            symbol: h_name.to_string(),
                            detail: format!("quantifier range reads history variable '{h_name}'"),
                        });
                    }
                }
                if let Some(&body) = appl.operands.first() {
                    check_next_branch(env, body, h_id, h_name, active, out);
                }
                pop_active(active, local_added);
                return;
            }
            if name == OP_ITE && appl.operands.len() == 3 {
                let mut ref_active = BTreeSet::new();
                if scan_refs(env, appl.operands[0], h_id, false, &mut ref_active, 0).any() {
                    out.push(HistoryViolation {
                        code: "HISTORY_READ_IN_ORIGINAL",
                        symbol: h_name.to_string(),
                        detail: format!("Next IF condition reads history variable '{h_name}'"),
                    });
                }
                check_next_branch(env, appl.operands[1], h_id, h_name, active, out);
                check_next_branch(env, appl.operands[2], h_id, h_name, active, out);
                pop_active(active, local_added);
                return;
            }
        }
        check_next_conjunction(env, cur, h_id, h_name, out);
    }
    pop_active(active, local_added);
}

fn check_next_conjunction(
    env: &Env<'_>,
    node: Nid,
    h_id: Nid,
    h_name: &str,
    out: &mut Vec<HistoryViolation>,
) {
    let mut conjs = Vec::new();
    collect_conjuncts(env, node, &mut conjs, 0);
    let mut update_count = 0usize;
    let mut ite_updates = Vec::new();
    for conj in conjs {
        if is_total_next_update(env, conj, h_id) {
            update_count += 1;
            continue;
        }
        let unwrapped = unwrap_node(env.sema, conj);
        if let Data::OpAppl(appl) = &env.sema.node(unwrapped).data {
            if op_name(env.sema, appl.operator) == Some(OP_ITE) && appl.operands.len() == 3 {
                let mut c_act = BTreeSet::new();
                let mut b1_act = BTreeSet::new();
                let mut b2_act = BTreeSet::new();
                if scan_refs(env, appl.operands[0], h_id, false, &mut c_act, 0).any() {
                    out.push(HistoryViolation {
                        code: "HISTORY_READ_IN_ORIGINAL",
                        symbol: h_name.to_string(),
                        detail: format!("IF condition reads history variable '{h_name}'"),
                    });
                }
                if scan_refs(env, appl.operands[1], h_id, false, &mut b1_act, 0).any()
                    || scan_refs(env, appl.operands[2], h_id, false, &mut b2_act, 0).any()
                {
                    ite_updates.push(unwrapped);
                }
                continue;
            }
        }
        let mut ref_active = BTreeSet::new();
        let refs = scan_refs(env, conj, h_id, false, &mut ref_active, 0);
        if refs.primed {
            out.push(HistoryViolation {
                code: "HISTORY_PARTIAL_OR_MISSING_ASSIGN",
                symbol: h_name.to_string(),
                detail: format!(
                    "Next conjunct constrains '{h_name}'' outside a total functional assignment"
                ),
            });
        } else if refs.unprimed {
            out.push(HistoryViolation {
                code: "HISTORY_READ_IN_ORIGINAL",
                symbol: h_name.to_string(),
                detail: format!("original Next conjunct reads history variable '{h_name}'"),
            });
        }
    }
    if update_count == 0 && ite_updates.len() == 1 {
        let mut active = BTreeSet::new();
        check_next_branch(env, ite_updates[0], h_id, h_name, &mut active, out);
        return;
    }
    if update_count != 1 || !ite_updates.is_empty() {
        out.push(HistoryViolation {
            code: "HISTORY_PARTIAL_OR_MISSING_ASSIGN",
            symbol: h_name.to_string(),
            detail: format!(
                "Next disjunct must update history variable '{h_name}' exactly once (found {update_count})"
            ),
        });
    }
}

fn pop_active(active: &mut BTreeSet<Nid>, local_added: Vec<Nid>) {
    for id in local_added {
        active.remove(&id);
    }
}
