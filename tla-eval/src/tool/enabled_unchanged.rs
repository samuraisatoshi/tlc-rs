//! `ENABLED` de `UNCHANGED`: o `UNCHANGED` de uma variável ou de uma tupla de variáveis, dentro do cálculo de `ENABLED`.
//!
//! Derivado de `tlc2/tool/impl/Tool.java (enabledUnchanged)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use tla_msg::ec;
use tla_sema::graph::{Data, Nid};
use tla_value::error::VResult;

use crate::action::{item_kind, ActionItemList};
use crate::context::Context;
use crate::obj::Obj;
use crate::opcode::*;
use crate::state::{State, StateFun};
use crate::tool::ToolInner;
use crate::values::LazyValue;

impl ToolInner {
    /// `enabledUnchanged(expr, acts, c, s0, s1)`.
    pub(super) fn enabled_unchanged(
        &self,
        expr: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &StateFun,
    ) -> VResult<Option<StateFun>> {
        crate::callstack::guard()?;
        let _frame = crate::callstack::enter(expr);
        let result = self.enabled_unchanged_impl(expr, acts, c, s0, s1);
        if let Err(error) = &result {
            crate::callstack::note_error(error.class);
        }
        result
    }

    fn enabled_unchanged_impl(
        &self,
        expr: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &StateFun,
    ) -> VResult<Option<StateFun>> {
        let s1_state = State::Fun(s1.clone());
        if let Some(var) = self.get_var(expr, c, true) {
            let var_name = self.name_tok(var);
            let v0 = self.eval(expr, c, s0, Some(&s1_state), eval_control::ENABLED)?;
            return match s1.lookup(var_name) {
                None => {
                    let s2 = s1.bind(var, var_name, v0);
                    self.enabled_acts(acts, s0, &s2)
                }
                Some(v1) => {
                    if v1.equals(&v0)? {
                        return self.enabled_acts(acts, s0, s1);
                    }
                    tla_msg::sink::print_warning(
                        ec::TLC_UNCHANGED_VARIABLE_CHANGED,
                        &[var_name_text(self, var), self.node_text(expr)],
                    );
                    Ok(None)
                }
            };
        }
        if matches!(self.sema.node(expr).data, Data::OpAppl(_)) {
            let appl = self.sema.op_appl(expr);
            let args = &appl.operands;
            let alen = args.len();
            let op_node = appl.operator;
            let opcode = self.op_code_of(op_node);
            if opcode == OPCODE_TUP {
                if alen != 0 {
                    let mut acts1 = acts.clone();
                    for arg in args.iter().skip(1) {
                        acts1 = acts1.cons(*arg, c.clone(), item_kind::UNCHANGED);
                    }
                    return self.enabled_unchanged(args[0], &acts1, c, s0, s1);
                }
                return self.enabled_acts(acts, s0, s1);
            }
            if opcode == 0 && alen == 0 {
                let val = self.lookup(op_node, c, false);
                match &val {
                    Obj::Value(value) => {
                        if let Some(lazy) = LazyValue::of(value) {
                            return self.enabled_unchanged(lazy.expr, acts, &lazy.con, s0, s1);
                        }
                    }
                    Obj::Node(node) if self.is_op_def(*node) => {
                        let body = self.op_body(*node);
                        return self.enabled_unchanged(body, acts, c, s0, s1);
                    }
                    Obj::Node(_) => {}
                }
                return self.enabled_acts(acts, s0, s1);
            }
        }
        let empty = self.empty_state();
        let v0 = self.eval(expr, c, s0, Some(&empty), eval_control::ENABLED)?;
        let v1 = self.eval(expr, c, &s1_state, Some(&empty), eval_control::PRIMED)?;
        if !v0.equals(&v1)? {
            return Ok(None);
        }
        self.enabled_acts(acts, s0, s1)
    }
}

/// O nome de uma variável para as mensagens.
fn var_name_text(tool: &ToolInner, var: Nid) -> String {
    tool.sema.name(var).to_string()
}
