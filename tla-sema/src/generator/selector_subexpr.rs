//! O modo `FindingSubExpr` de `selectorToNode`: escolhe, no nó corrente, o operando que a parte
//! do seletor (`!2`, `!<<`, `!@`, `!(a, b)`) indica.
//!
//! Derivado de `Generator.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use super::selector::{Selector, AT_SEL, COLON_SEL, NAME_SEL, NULL_SEL};
use super::selector_node::{Step, Walk, FINDING_OP_NAME, FINDING_SUB_EXPR};
use super::Generator;
use crate::ast::*;
use crate::graph::*;

fn at(items: &[Nid], index: i32) -> Nid {
    items.get((index - 1) as usize).copied().unwrap_or_else(|| {
        panic!(
            "ArrayIndexOutOfBoundsException: Index {} out of bounds",
            index - 1
        )
    })
}

impl Generator<'_> {
    /// O modo `FindingSubExpr`.
    pub(crate) fn mode_finding_sub_expr(&mut self, sel: &Selector, w: &mut Walk, cm: Nid) -> Step {
        let i = w.idx as usize;
        if sel.ops[i] == COLON_SEL {
            if Generator::colon_misplaced(sel, w) {
                self.error(
                    &sel.ops_stn[i],
                    "`!:' can be used only after a name and either at the end after an\noperator name or before an operator name.",
                );
                return Ok(Some(self.null_oan));
            }
        } else if w.cur_node.is_null() {
            self.error(
                &sel.ops_stn[i],
                "Subexpression selection failed, probably due to an error in the selected expression.",
            );
            return Ok(Some(self.null_oan));
        } else {
            let kind = self.s.kind(w.cur_node);
            let early = match kind {
                LET_IN_KIND => self.sub_let_in(sel, w)?,
                OP_APPL_KIND => self.sub_op_appl(sel, w, cm)?,
                ASSUME_PROVE_KIND => self.sub_assume_prove(sel, w)?,
                OP_ARG_KIND => self.sub_op_arg(sel, w, cm)?,
                USER_DEFINED_OP_KIND | BUILT_IN_KIND | NUMBERED_PROOF_STEP_KIND => {
                    return self.abort(
                        &sel.ops_stn[i],
                        "Internal error:  Should not have been able to select this node.",
                    );
                }
                AT_NODE_KIND | DECIMAL_KIND | NUMERAL_KIND | STRING_KIND | FORMAL_PARAM_KIND
                | CONSTANT_DECL_KIND | VARIABLE_DECL_KIND | BOUND_SYMBOL_KIND => {
                    self.error(
                        &sel.ops_stn[i],
                        "Selecting subexpression of expression that has none.",
                    );
                    return Ok(Some(self.null_oan));
                }
                LABEL_KIND => {
                    w.cur_node = self.s.label_body(w.cur_node);
                    w.idx -= 1;
                    None
                }
                _ => return self.abort(&sel.ops_stn[i], "Internal error:  Unknown node kind."),
            };
            if early.is_some() {
                return Ok(early);
            }
        }
        let i = w.idx;
        if self.is_null_selection(w.cur_node, sel, i) {
            return Ok(Some(self.null_oan));
        }
        if i != sel.ops.len() as isize - 1 {
            let next = (i + 1) as usize;
            if sel.ops[next] == NAME_SEL {
                while self.s.kind(w.cur_node) == LABEL_KIND {
                    w.cur_node = self.s.label_body(w.cur_node);
                    if self.is_null_selection(w.cur_node, sel, i) {
                        return Ok(Some(self.null_oan));
                    }
                }
                if self.s.kind(w.cur_node) == LET_IN_KIND {
                    w.let_in_context = Some(self.s.let_in_context(w.cur_node));
                    w.mode = FINDING_OP_NAME;
                    w.first_finding_op_name = false;
                } else {
                    let at_ops = &sel.ops_stn[i as usize];
                    self.error(at_ops, "A name selector here must be from a LET clause.");
                    return Ok(Some(self.null_oan));
                }
            } else if sel.ops[next] == COLON_SEL {
                self.error(
                    &sel.ops_stn[i as usize],
                    "!: should not follow an operand selector.",
                );
                return Ok(Some(self.null_oan));
            }
        }
        w.prev_mode = FINDING_SUB_EXPR;
        Ok(None)
    }

    fn sub_let_in(&mut self, sel: &Selector, w: &mut Walk) -> Step {
        let i = w.idx as usize;
        if Generator::arg_num(sel.ops[i], 1) == 1 {
            w.cur_node = self.s.let_in_body(w.cur_node);
            Ok(None)
        } else {
            self.error(&sel.ops_stn[i], "A LET/IN expression has only one operand.");
            Ok(Some(self.null_oan))
        }
    }

    fn sub_op_appl(&mut self, sel: &Selector, w: &mut Walk, cm: Nid) -> Step {
        let i = w.idx as usize;
        let appl = self.s.op_appl(w.cur_node).clone();
        let op_kind = self.s.kind(appl.operator);
        if matches!(
            op_kind,
            FORMAL_PARAM_KIND | CONSTANT_DECL_KIND | USER_DEFINED_OP_KIND
        ) {
            let temp = Generator::arg_num(sel.ops[i], self.s.arity(appl.operator));
            if temp == -1 {
                self.report_selector_error(sel, i);
                return Ok(Some(self.null_oan));
            }
            w.cur_node = at(&appl.operands, temp);
            return Ok(None);
        }
        if op_kind != BUILT_IN_KIND {
            let text = format!(
                "Choosing operand `{}' of subexpression with no operands.",
                Generator::selector_item_to_string(sel, i)
            );
            self.error(&sel.ops_stn[i], &text);
            return Ok(Some(self.null_oan));
        }
        let name = self.s.name(appl.operator);
        match &*name {
            OP_RC | OP_SOR => {
                let temp = Generator::arg_num(sel.ops[i], appl.operands.len() as i32);
                if temp == -1 {
                    self.report_selector_error(sel, i);
                    return Ok(Some(self.null_oan));
                }
                let pair = at(&appl.operands, temp);
                self.expect_pair(sel, i, pair)?;
                w.cur_node = at(&self.s.op_appl(pair).operands, 2);
            }
            OP_CASE => {
                if i == sel.ops.len() - 1 {
                    self.error(
                        &sel.ops_stn[i],
                        "Subexpression of CASE must have form !i!j.",
                    );
                    return Ok(Some(self.null_oan));
                }
                let temp = Generator::arg_num(sel.ops[i], appl.operands.len() as i32);
                if temp == -1 {
                    self.report_selector_error(sel, i);
                    return Ok(Some(self.null_oan));
                }
                let pair = at(&appl.operands, temp);
                self.expect_pair(sel, i, pair)?;
                w.idx += 1;
                let j = w.idx as usize;
                let temp = Generator::arg_num(sel.ops[j], 2);
                if temp == -1 {
                    self.error(
                        &sel.ops_stn[j],
                        "Second selector for CASE subexpression must specify  one of two operands.",
                    );
                    return Ok(Some(self.null_oan));
                }
                w.cur_node = at(&self.s.op_appl(pair).operands, temp);
                if w.cur_node.is_null() {
                    self.error(&sel.ops_stn[j], "Selecting OTHER in a CASE statement.");
                    return Ok(Some(self.null_oan));
                }
            }
            OP_EXC => {
                let temp = Generator::arg_num(sel.ops[i], appl.operands.len() as i32);
                if temp == -1 {
                    self.report_selector_error(sel, i);
                    return Ok(Some(self.null_oan));
                }
                if temp > 1 {
                    self.error(
                        &sel.ops_stn[i],
                        "Selecting subexpression of an EXCEPT not yet implemented.",
                    );
                    return Ok(Some(self.null_oan));
                }
                w.cur_node = at(&appl.operands, temp);
                if self.is_null_selection(w.cur_node, sel, w.idx) {
                    return Ok(Some(self.null_oan));
                }
            }
            _ => return self.sub_general_builtin(sel, w, &appl, cm),
        }
        Ok(None)
    }

    /// `curOpApplNode.getOperator().getName() != OP_pair` aborta.
    fn expect_pair(&mut self, sel: &Selector, i: usize, pair: Nid) -> super::GenResult<()> {
        let operator = self.s.op_appl(pair).operator;
        if &*self.s.name(operator) != OP_PAIR {
            self.s.errors.add_abort(
                &sel.ops_stn[i].location(),
                "Internal error: Expecting $Pair and didn't find it.",
                true,
            )?;
        }
        Ok(())
    }

    /// Os demais embutidos: operandos comuns ou quantificadores com símbolos ligados.
    fn sub_general_builtin(
        &mut self,
        sel: &Selector,
        w: &mut Walk,
        appl: &OpAppl,
        cm: Nid,
    ) -> Step {
        let i = w.idx as usize;
        let bounded = self.s.number_of_bounded_bound_symbols(w.cur_node);
        let unbounded_empty = appl
            .unbounded_bound_symbols
            .as_ref()
            .is_none_or(Vec::is_empty);
        if bounded == 0 && unbounded_empty {
            let temp = Generator::arg_num(sel.ops[i], appl.operands.len() as i32);
            if temp == -1 {
                self.report_selector_error(sel, i);
                return Ok(Some(self.null_oan));
            }
            w.cur_node = at(&appl.operands, temp);
            return Ok(None);
        }
        if sel.ops[i] == NULL_SEL || sel.ops[i] == AT_SEL {
            let symbols: Vec<Nid> = if bounded > 0 {
                appl.bounded_bound_symbols
                    .as_ref()
                    .map(|groups| groups.iter().flatten().copied().collect())
                    .unwrap_or_default()
            } else {
                appl.unbounded_bound_symbols
                    .clone()
                    .expect("NullPointerException: símbolos de quantificação")
            };
            w.params.extend(symbols.iter().copied());
            if sel.ops[i] == NULL_SEL {
                let args = sel.args[i]
                    .as_ref()
                    .expect("NullPointerException: argumentos do seletor")
                    .heirs();
                let given = (args.len() - 1) / 2;
                if symbols.len() != given {
                    let text = format!(
                        "Selector with {given} argument(s) used for quantifier with {} bound identifier(s).",
                        symbols.len()
                    );
                    self.error(&sel.ops_stn[i], &text);
                    return Ok(Some(self.null_oan));
                }
                for n in 0..given {
                    let node = self.generate_expression(&args[2 * n + 1], cm)?;
                    w.all_args.push(node);
                }
            }
            w.cur_node = at(&appl.operands, 1);
        } else {
            let temp = Generator::arg_num(sel.ops[i], appl.ranges.len() as i32);
            if temp == -1 {
                self.report_selector_error(sel, i);
                return Ok(Some(self.null_oan));
            }
            w.cur_node = at(&appl.ranges, temp);
        }
        Ok(None)
    }

    fn sub_assume_prove(&mut self, sel: &Selector, w: &mut Walk) -> Step {
        let i = w.idx as usize;
        let ap = w.cur_node;
        if self.s.ap_is_suffices(ap) && !w.in_ap_suffices {
            if Generator::arg_num(sel.ops[i], 1) != 1 {
                self.error(
                    &sel.ops_stn[i],
                    "Accessing non-existent subexpression of a SUFFICES",
                );
                return Ok(Some(self.null_oan));
            }
            w.in_ap_suffices = true;
            return Ok(None);
        }
        w.in_ap_suffices = false;
        let assumes = self.s.ap_assumes(ap);
        let temp = Generator::arg_num(sel.ops[i], 1 + assumes.len() as i32);
        if temp == -1 {
            self.report_selector_error(sel, i);
            return Ok(Some(self.null_oan));
        }
        if self.illegal_ap_pos_ref(ap, temp as usize) {
            self.error(
                &sel.ops_stn[i],
                "Accessing ASSUME/PROVE clause within the scope of a declaration\n from outside that declaration's scope.",
            );
            return Ok(Some(self.null_oan));
        }
        if temp as usize <= assumes.len() {
            w.cur_node = assumes[temp as usize - 1];
            if self.is_null_selection(w.cur_node, sel, w.idx) {
                return Ok(Some(self.null_oan));
            }
            if self.s.kind(w.cur_node) == NEW_SYMB_KIND && i != sel.args.len() - 1 {
                self.error(
                    &sel.ops_stn[i],
                    "Selected a subexpression of a NEW clause of an ASSUME.",
                );
                return Ok(Some(self.null_oan));
            }
        } else {
            w.cur_node = self.s.ap_prove(ap);
        }
        Ok(None)
    }

    fn sub_op_arg(&mut self, sel: &Selector, w: &mut Walk, cm: Nid) -> Step {
        let i = w.idx as usize;
        let op = match &self.s.node(w.cur_node).data {
            Data::OpArg(arg) => arg.op,
            other => panic!("ClassCastException: {other:?} não é OpArgNode"),
        };
        if self.s.kind(op) != USER_DEFINED_OP_KIND || &*self.s.name(op) != "LAMBDA" {
            self.error(
                &sel.ops_stn[i],
                "Trying to select subexpression of an operator argument.",
            );
            return Ok(Some(self.null_oan));
        }
        if sel.ops[i] != NULL_SEL && sel.ops[i] != AT_SEL {
            let text = format!(
                "Cannot use !{} to select subexpression of a LAMBDA.",
                sel.op_names[i]
            );
            self.error(&sel.ops_stn[i], &text);
            return Ok(Some(self.null_oan));
        }
        let arity = self.s.arity(op);
        if sel.ops[i] == NULL_SEL {
            let args = sel.args[i]
                .as_ref()
                .expect("NullPointerException: argumentos do seletor")
                .heirs();
            let given = (args.len() as i32 - 1) / 2;
            if arity != given {
                let text = format!(
                    "Selector with {given}arguments used for LAMBDA expression taking {arity} arguments."
                );
                self.error(&sel.ops_stn[i], &text);
                return Ok(Some(self.null_oan));
            }
            for n in 0..given as usize {
                let node = self.generate_expression(&args[2 * n + 1], cm)?;
                w.all_args.push(node);
            }
        }
        let (params, body) = {
            let def = self.s.op_def(op);
            (def.params.clone().unwrap_or_default(), def.body)
        };
        w.params
            .extend(params.into_iter().take(arity.max(0) as usize));
        w.cur_node = body;
        Ok(None)
    }
}
