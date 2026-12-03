//! `selectorToNode`: a resolução de um identificador qualificado (`Op!1!Name(x)!@`) até o nó
//! semântico que ele nomeia. Uma máquina de três modos: achar o nome de um operador, seguir
//! rótulos e escolher subexpressões. Este arquivo tem o laço, os dois primeiros modos e o
//! fecho; o modo de subexpressão fica em `selector_subexpr`.
//!
//! Derivado de `Generator.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use tla_syntax::parser::kinds as k;

use super::selector::{Selector, COLON_SEL, NAME_SEL, NULL_SEL};
use super::{GenResult, Generator};
use crate::ast::*;
use crate::context::{Cid, CtxKey};
use crate::graph::*;
use crate::syntax::Stn;

pub(crate) const FINDING_OP_NAME: i32 = 11;
pub(crate) const FOLLOWING_LABELS: i32 = 22;
pub(crate) const FINDING_SUB_EXPR: i32 = 33;

/// O estado de `selectorToNode` entre as voltas do laço.
pub(crate) struct Walk {
    pub subst_in_prefix: Vec<Nid>,
    pub params: Vec<Nid>,
    pub all_args: Vec<Nid>,
    pub cur_name: Option<Us>,
    pub new_name: Option<Us>,
    pub cur_node: Nid,
    pub idx: isize,
    pub mode: i32,
    pub prev_mode: i32,
    pub let_in_context: Option<Cid>,
    pub op_def_arity_found: i32,
    pub op_def_args: Vec<Nid>,
    pub first_finding_op_name: bool,
    pub sub_expr_of: Nid,
    pub in_ap_suffices: bool,
}

/// O que um modo devolve: `Some(nó)` é um `return` de `selectorToNode`.
pub(crate) type Step = GenResult<Option<Nid>>;

fn resolve(name: &str) -> Us {
    Us::from(tla_syntax::parser::resolve_synonym(name))
}

impl Generator<'_> {
    /// `selectorToNode(sel, expectedArity, isFact, isDef, cm)`.
    pub(crate) fn selector_to_node(
        &mut self,
        sel: &Selector,
        expected_arity: i32,
        is_fact: bool,
        is_def: bool,
        cm: Nid,
    ) -> GenResult<Nid> {
        let mut walk = Walk {
            subst_in_prefix: Vec::new(),
            params: Vec::new(),
            all_args: Vec::new(),
            cur_name: None,
            new_name: None,
            cur_node: Nid::NULL,
            idx: 0,
            mode: FINDING_OP_NAME,
            prev_mode: -999,
            let_in_context: None,
            op_def_arity_found: 0,
            op_def_args: Vec::new(),
            first_finding_op_name: true,
            sub_expr_of: Nid::NULL,
            in_ap_suffices: false,
        };
        while (walk.idx as usize) < sel.args.len() {
            let i = walk.idx as usize;
            if ((sel.ops[i] != NAME_SEL && sel.ops[i] != NULL_SEL) || expected_arity != 0)
                && sel.args[i].is_some()
            {
                let text = format!(
                    "Selector `{}' should not have argument(s).",
                    Generator::selector_item_to_string(sel, i)
                );
                self.error(&sel.ops_stn[i], &text);
                return Ok(self.null_oan);
            }
            if let Some(args) = &sel.args[i] {
                if args.kind() != k::N_OpArgs {
                    return self.abort(args, "Internal error: Unexpected syntax node kind.");
                }
            }
            let step = match walk.mode {
                FINDING_OP_NAME => {
                    self.mode_finding_op_name(sel, &mut walk, expected_arity, is_fact, is_def, cm)?
                }
                FOLLOWING_LABELS => {
                    self.mode_following_labels(sel, &mut walk, expected_arity, cm)?
                }
                FINDING_SUB_EXPR => self.mode_finding_sub_expr(sel, &mut walk, cm)?,
                _ => return self.abort(&sel.sel_stn, "Internal error: Unexpected mode"),
            };
            if let Some(node) = step {
                return Ok(node);
            }
            walk.idx += 1;
        }
        self.finish_selection(sel, walk, expected_arity, is_fact, is_def, cm)
    }

    /// O modo `FindingOpName`.
    fn mode_finding_op_name(
        &mut self,
        sel: &Selector,
        w: &mut Walk,
        expected_arity: i32,
        is_fact: bool,
        is_def: bool,
        cm: Nid,
    ) -> Step {
        let mut new_symbol = Nid::NULL;
        let mut temp_args: Vec<Stn> = Vec::new();
        while new_symbol.is_null() && (w.idx as usize) < sel.args.len() {
            let i = w.idx as usize;
            w.new_name = if sel.ops[i] == NAME_SEL {
                let simple = resolve(&sel.op_names[i]);
                Some(match &w.cur_name {
                    None => simple,
                    Some(cur) => {
                        let joined = Us::from(format!("{cur}!{simple}"));
                        tla_intern::intern(&joined);
                        joined
                    }
                })
            } else {
                None
            };
            if w.cur_name.is_none() && sel.ops[i] != NAME_SEL {
                if i == 0 {
                    let text = format!("Need name or step number here, not `{}'.", sel.op_names[i]);
                    self.error(&sel.ops_stn[i], &text);
                    return Ok(Some(self.null_oan));
                }
                return self.abort(&sel.ops_stn[i], "Internal error: should have name here.");
            }
            if let Some(name) = &w.new_name {
                new_symbol = match w.let_in_context {
                    None => self.st.resolve_symbol(self.s, name).unwrap_or(Nid::NULL),
                    Some(context) => self
                        .s
                        .ctx(context)
                        .get_symbol(&CtxKey::Name(name.clone()))
                        .unwrap_or(Nid::NULL),
                };
            }
            if new_symbol.is_null() {
                w.cur_name = w.new_name.clone();
                if let Some(args) = &sel.args[i] {
                    let heirs = args.heirs();
                    for n in 0..(heirs.len() - 1) / 2 {
                        temp_args.push(heirs[2 * n + 1].clone());
                    }
                }
                w.idx += 1;
            }
        }
        if new_symbol.is_null() {
            let last = sel.args.len() - 1;
            let eidx = if (w.idx as usize) < sel.args.len() {
                w.idx as usize
            } else {
                last
            };
            let text = format!(
                "Unknown operator: `{}'.",
                Generator::selector_item_to_string(sel, eidx)
            );
            self.error(&sel.ops_stn[eidx], &text);
            return Ok(Some(self.null_oan));
        }
        let i = w.idx as usize;
        if self.s.kind(new_symbol) == MODULE_KIND {
            let text = format!("Module name ({}) not allowed here.", sel.op_names[i]);
            self.error(&sel.ops_stn[i], &text);
            return Ok(Some(self.null_oan));
        }
        w.cur_node = new_symbol;
        w.cur_name = w.new_name.clone();
        let cur_name: Us = w.cur_name.clone().expect("NullPointerException: curName");
        match self.s.kind(new_symbol) {
            CONSTANT_DECL_KIND
            | VARIABLE_DECL_KIND
            | FORMAL_PARAM_KIND
            | BUILT_IN_KIND
            | NEW_CONSTANT_KIND
            | NEW_VARIABLE_KIND
            | NEW_STATE_KIND
            | NEW_ACTION_KIND
            | NEW_TEMPORAL_KIND
            | NUMBERED_PROOF_STEP_KIND => {
                if i != 0 {
                    return self.abort(
                        &sel.sel_stn,
                        "Internal error: impossible naming of declaration.",
                    );
                } else if sel.ops.len() != 1 {
                    let text = format!("Cannot take subexpression of `{}'.", cur_name);
                    self.error(&sel.ops_stn[i], &text);
                    return Ok(Some(self.null_oan));
                }
            }
            USER_DEFINED_OP_KIND | THM_OR_ASSUMP_DEF_KIND | MODULE_INSTANCE_KIND => {}
            _ => return self.abort(&sel.ops_stn[i], "Internal error: unexpected node kind."),
        }
        // As espécies do primeiro grupo caem, como no `switch` de Java, no código do segundo.
        let node_arity = self.s.arity(new_symbol);
        if expected_arity == 0 {
            let op_args = sel.args[i].clone();
            if let Some(args) = &op_args {
                let heirs = args.heirs();
                for n in 0..(heirs.len() - 1) / 2 {
                    temp_args.push(heirs[2 * n + 1].clone());
                }
            }
            if w.op_def_arity_found + temp_args.len() as i32 != node_arity {
                let text = format!(
                    "The operator {} requires {} arguments.",
                    cur_name,
                    node_arity - w.op_def_arity_found
                );
                let at = match &op_args {
                    None => sel.sel_stn.clone(),
                    Some(args) => args.clone(),
                };
                self.error(&at, &text);
                return Ok(Some(self.null_oan));
            }
            for (n, arg) in temp_args.iter().enumerate() {
                let node = self.generate_expr_or_op_arg(
                    new_symbol,
                    &sel.ops_stn[i],
                    n + w.op_def_arity_found as usize,
                    arg,
                    cm,
                )?;
                w.op_def_args.push(node);
            }
        }
        w.op_def_arity_found = node_arity;
        if self.s.kind(w.cur_node) == MODULE_INSTANCE_KIND {
            if i == sel.ops.len() - 1 && !(is_def || is_fact) {
                let text = format!("Operator name {} is incomplete.", cur_name);
                self.error(&sel.ops_stn[i], &text);
                return Ok(Some(self.null_oan));
            }
        } else {
            let kind = self.s.kind(w.cur_node);
            if kind == USER_DEFINED_OP_KIND
                && !self.s.op_def(w.cur_node).is_defined
                && sel.ops.len() != 1
            {
                let text = format!(
                    "Subexpression of  `{}' used inside the operator's definition.",
                    cur_name
                );
                self.error(&sel.ops_stn[i], &text);
                return Ok(Some(self.null_oan));
            }
            if w.first_finding_op_name
                && (kind == USER_DEFINED_OP_KIND || kind == THM_OR_ASSUMP_DEF_KIND)
            {
                w.sub_expr_of = w.cur_node;
            }
            if i != sel.ops.len() - 1 {
                let (op_params, mut new_node) = if kind == USER_DEFINED_OP_KIND {
                    let def = self.s.op_def(w.cur_node);
                    (def.params.clone().unwrap_or_default(), def.body)
                } else {
                    (self.s.thm_params(w.cur_node), self.s.thm_body(w.cur_node))
                };
                w.params.extend(op_params);
                w.cur_name = None;
                w.mode = if sel.ops[i + 1] == NAME_SEL {
                    FOLLOWING_LABELS
                } else {
                    FINDING_SUB_EXPR
                };
                w.all_args.append(&mut w.op_def_args);
                w.op_def_arity_found = 0;
                if !new_node.is_null() {
                    while self.s.kind(new_node) == SUBST_IN_KIND {
                        w.subst_in_prefix.push(new_node);
                        new_node = self.s.subst_in_body(new_node);
                    }
                    while self.s.kind(new_node) == AP_SUBST_IN_KIND {
                        w.subst_in_prefix.push(new_node);
                        new_node = self.s.subst_in_body(new_node);
                    }
                }
                if w.mode == FINDING_SUB_EXPR {
                    w.cur_node = new_node;
                }
            }
        }
        w.prev_mode = FINDING_OP_NAME;
        Ok(None)
    }

    /// O modo `FollowingLabels`.
    fn mode_following_labels(
        &mut self,
        sel: &Selector,
        w: &mut Walk,
        expected_arity: i32,
        cm: Nid,
    ) -> Step {
        let i = w.idx as usize;
        let kind = self.s.kind(w.cur_node);
        if (w.prev_mode == FINDING_OP_NAME
            && kind != USER_DEFINED_OP_KIND
            && kind != THM_OR_ASSUMP_DEF_KIND)
            || (w.prev_mode != FINDING_OP_NAME && kind != LABEL_KIND)
        {
            return self.abort(
                &sel.sel_stn,
                "Unexpected node kind in FollowingLabels mode.",
            );
        }
        let Some(label) = self.s.node_label(w.cur_node, &sel.op_names[i]) else {
            let text = format!("Cannot find label `{}'.", sel.op_names[i]);
            self.error(&sel.ops_stn[i], &text);
            return Ok(Some(self.null_oan));
        };
        w.cur_node = label;
        if self.illegal_label_ref(label, &sel.ops_stn[i])? {
            let text = format!(
                "Accessing subexpression labeled `{}' of ASSUME/PROVE clause within the scope of a declaration\n from outside that declaration's scope.",
                sel.op_names[i]
            );
            self.error(&sel.ops_stn[i], &text);
            return Ok(Some(self.null_oan));
        }
        let arity = self.s.arity(label);
        if expected_arity == 0 {
            let given = match &sel.args[i] {
                None => 0,
                Some(args) => (args.heirs().len() as i32 - 1) / 2,
            };
            if arity != given {
                let text = format!(
                    "Label `{}' used with wrong number of arguments.",
                    sel.op_names[i]
                );
                self.error(&sel.ops_stn[i], &text);
                return Ok(Some(self.null_oan));
            }
            for n in 0..arity as usize {
                let args = sel.args[i]
                    .as_ref()
                    .expect("NullPointerException: argumentos do rótulo")
                    .heirs();
                let node = self.generate_expression(&args[2 * n + 1], cm)?;
                w.all_args.push(node);
            }
        }
        let label_params = self.s.label_params(label);
        w.params.extend(label_params);
        if i + 1 < sel.ops.len() && sel.ops[i + 1] != NAME_SEL {
            w.mode = FINDING_SUB_EXPR;
        }
        if w.mode == FINDING_SUB_EXPR || i == sel.ops.len() {
            w.cur_node = self.s.label_body(label);
        }
        w.prev_mode = FOLLOWING_LABELS;
        Ok(None)
    }

    /// `COLON_SEL` só vale depois de um nome, no fim ou antes de outro nome.
    pub(crate) fn colon_misplaced(sel: &Selector, w: &Walk) -> bool {
        let i = w.idx as usize;
        sel.ops[i] == COLON_SEL
            && (w.prev_mode == FINDING_SUB_EXPR
                || !((i == sel.ops.len() - 1 && w.prev_mode == FINDING_OP_NAME)
                    || (i + 1 < sel.ops.len() && sel.ops[i + 1] == NAME_SEL)))
    }
}
