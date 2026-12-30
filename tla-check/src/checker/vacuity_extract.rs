use tla_eval::context::Context;
use tla_eval::lock::lock;
use tla_eval::obj::Obj;
use tla_eval::opcode::*;
use tla_eval::tool::ToolInner;
use tla_eval::values::LazyValue;
use tla_sema::graph::{Data, Nid};

use super::{EvalStep, Extracted, LeafProbe, Probe, VacuityKind};

const MAX_EXTRACT_DEPTH: usize = 64;
const MAX_FORMULA_CHARS: usize = 120;

#[derive(Clone, Copy)]
enum WalkMode {
    Invariant,
    Property,
    Fairness,
}

struct Walker<'a> {
    tool: &'a ToolInner,
    symbol: &'a str,
    root_con: &'a Context,
    mode: WalkMode,
    steps: Vec<EvalStep>,
    out: Extracted,
}

pub(super) fn collect_all(tool: &ToolInner) -> Extracted {
    let (invariants, implied_temporals, temporals) = {
        let spec = lock(&tool.spec);
        (
            spec.invariants.clone(),
            spec.implied_temporals.clone(),
            spec.temporals.clone(),
        )
    };
    let mut out = Extracted {
        probes: Vec::new(),
        metas: Vec::new(),
    };
    for (action, name) in &invariants {
        let con = tool.action_context(action, false);
        out = walk_root(tool, action.pred, &con, name, WalkMode::Invariant, out);
    }
    for (action, name) in &implied_temporals {
        let con = tool.action_context(action, false);
        out = walk_root(tool, action.pred, &con, name, WalkMode::Property, out);
    }
    for (action, name) in &temporals {
        let con = tool.action_context(action, false);
        out = walk_root(tool, action.pred, &con, name, WalkMode::Fairness, out);
    }
    out
}

fn walk_root(
    tool: &ToolInner,
    node: Nid,
    root_con: &Context,
    symbol: &str,
    mode: WalkMode,
    out: Extracted,
) -> Extracted {
    let mut walker = Walker {
        tool,
        symbol,
        root_con,
        mode,
        steps: Vec::new(),
        out,
    };
    walker.walk(node, root_con, 0);
    walker.out
}

impl Walker<'_> {
    fn push_probe(&mut self, leaf: LeafProbe, kind: VacuityKind, display_node: Nid) {
        self.out.probes.push(Probe {
            root_con: self.root_con.clone(),
            steps: self.steps.clone(),
            leaf,
        });
        self.out.metas.push((
            kind,
            self.symbol.to_string(),
            sanitize_formula(self.tool, display_node),
        ));
    }

    fn walk(&mut self, node: Nid, con: &Context, depth: usize) {
        if depth > MAX_EXTRACT_DEPTH {
            return;
        }
        match &self.tool.sema.node(node).data {
            Data::Label(lb) => self.walk(lb.body, con, depth + 1),
            Data::LetIn(li) => self.walk(li.body, con, depth + 1),
            Data::SubstIn(_) | Data::ApSubstIn(_) => {
                let (body, con1) = subst_step(self.tool, node, con);
                self.steps.push(EvalStep::Subst(node));
                self.walk(body, &con1, depth + 1);
                self.steps.pop();
            }
            Data::OpAppl(appl) => {
                let (opcode, expanded) = resolve_op(self.tool, node, con);
                if let Some((body, con1, step)) = expanded {
                    let pushed = step.is_some();
                    if let Some(s) = step {
                        self.steps.push(s);
                    }
                    self.walk(body, &con1, depth + 1);
                    if pushed {
                        self.steps.pop();
                    }
                    return;
                }
                self.walk_appl(node, &appl.operands, opcode, con, depth);
            }
            _ => {}
        }
    }

    fn walk_appl(&mut self, node: Nid, operands: &[Nid], opcode: i32, con: &Context, depth: usize) {
        match (self.mode, opcode) {
            (_, OPCODE_CL | OPCODE_LAND | OPCODE_NOP) => {
                for &arg in operands {
                    self.walk(arg, con, depth + 1);
                }
            }
            (WalkMode::Property, OPCODE_BOX) => {
                for &arg in operands {
                    self.walk(arg, con, depth + 1);
                }
            }
            (WalkMode::Invariant | WalkMode::Fairness, OPCODE_BF) => {
                self.steps.push(EvalStep::Quant(node));
                self.walk(operands[0], con, depth + 1);
                self.steps.pop();
            }
            (WalkMode::Invariant, OPCODE_IMPLIES) if operands.len() == 2 => {
                let lhs = operands[0];
                let rhs = operands[1];
                if self.tool.get_level_bound(lhs, con) <= 1 {
                    self.push_probe(
                        LeafProbe::EvalTrue(lhs),
                        VacuityKind::InvariantAntecedent,
                        lhs,
                    );
                    self.steps.push(EvalStep::Guard(lhs));
                    self.walk(rhs, con, depth + 1);
                    self.steps.pop();
                }
            }
            (WalkMode::Property, OPCODE_LEADTO) if operands.len() == 2 => {
                let lhs = operands[0];
                if self.tool.get_level_bound(lhs, con) <= 1 {
                    self.push_probe(
                        LeafProbe::EvalTrue(lhs),
                        VacuityKind::LeadstoAntecedent,
                        lhs,
                    );
                }
            }
            (WalkMode::Fairness, OPCODE_WF | OPCODE_SF) if operands.len() == 2 => {
                self.push_probe(
                    LeafProbe::Enabled {
                        action: operands[1],
                        subscript: operands[0],
                    },
                    VacuityKind::FairnessNeverEnabled,
                    node,
                );
            }
            _ => {}
        }
    }
}

fn sanitize_formula(tool: &ToolInner, node: Nid) -> String {
    let collapsed = tool
        .node_text(node)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let mut chars = collapsed.chars();
    let head: String = chars.by_ref().take(MAX_FORMULA_CHARS).collect();
    if chars.next().is_some() {
        format!("{head}...")
    } else {
        head
    }
}

fn resolve_op(
    tool: &ToolInner,
    node: Nid,
    con: &Context,
) -> (i32, Option<(Nid, Context, Option<EvalStep>)>) {
    let Data::OpAppl(appl) = &tool.sema.node(node).data else {
        return (0, None);
    };
    let code = op_code(&tool.sema.name(appl.operator));
    if code != 0 {
        return (code, None);
    }
    match tool.lookup(appl.operator, con, false) {
        Obj::Node(def) if tool.sema.is_op_def(def) => {
            let def_code = op_code(&tool.sema.name(def));
            if def_code != 0 {
                return (def_code, None);
            }
            let op_def = tool.sema.op_def(def);
            if op_def.in_recursive {
                return (0, None);
            }
            let formals = op_def.params.as_deref().unwrap_or(&[]);
            if formals.len() == appl.operands.len() {
                let con1 = if formals.is_empty() {
                    con.clone()
                } else {
                    tool.get_op_context(def, &appl.operands, con, false)
                };
                let step = (!formals.is_empty()).then(|| EvalStep::OpCall {
                    def,
                    args: appl.operands.clone(),
                });
                return (0, Some((op_def.body, con1, step)));
            }
        }
        Obj::Value(val) if appl.operands.is_empty() => {
            if let Some(lazy) = LazyValue::of(&val) {
                return (0, Some((lazy.expr, lazy.con.clone(), None)));
            }
        }
        _ => {}
    }
    (0, None)
}

fn subst_step(tool: &ToolInner, node: Nid, con: &Context) -> (Nid, Context) {
    match &tool.sema.node(node).data {
        Data::SubstIn(subst) | Data::ApSubstIn(subst) => {
            let mut con1 = con.clone();
            for sub in &subst.substs {
                con1.push(sub.op, tool.get_val(sub.expr, con, false));
            }
            (subst.body, con1)
        }
        _ => (node, con.clone()),
    }
}
