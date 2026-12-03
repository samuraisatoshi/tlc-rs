//! A avaliação de uma aplicação de operador (`Tool.evalAppl`): resolve o operador (definido pelo usuário, valor, método de módulo) e despacha os operadores embutidos aos grupos de `eval_sets`, `eval_funcs` e `eval_logic`.
//!
//! Derivado de `tlc2/tool/impl/Tool.java (evalAppl, evalApplImpl)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use tla_msg::ec;
use tla_sema::ast::*;
use tla_sema::graph::Nid;
use tla_value::error::{fail_params, VResult};
use tla_value::Value;

use crate::context::Context;
use crate::obj::Obj;
use crate::opcode::*;
use crate::state::State;
use crate::tool::ToolInner;
use crate::values::{LazyValue, MethodValue};

impl ToolInner {
    /// `evalAppl(expr, c, s0, s1, control)`. Quem chama (`eval_impl`) já fez a guarda, empilhou a
    /// expressão e trata o erro; repetir aqui custava dois atômicos e um quadro por nó de aplicação.
    pub(super) fn eval_appl(
        &self,
        expr: Nid,
        c: &Context,
        s0: &State,
        s1: Option<&State>,
        control: i32,
    ) -> VResult<Value> {
        // `cm = cm.getAndIncrement(expr)`: a cobertura conta a avaliação deste nó (CD-TLARS-049).
        let counted = crate::coverage::count(expr);
        let result = self.eval_appl_impl(expr, c, s0, s1, control);
        crate::coverage::leave(counted);
        result
    }

    fn eval_appl_impl(
        &self,
        expr: Nid,
        c: &Context,
        s0: &State,
        s1: Option<&State>,
        control: i32,
    ) -> VResult<Value> {
        if crate::tool::ir_stats::enabled() {
            crate::tool::ir_stats::count_op_appl();
        }
        // Leitura de variável de estado (card CD-TLARS-025, item 5): com o símbolo fora de todos os
        // elos do contexto, o valor é o do estado e não há operador a aplicar; valores definidos
        // pelo avaliador (`Value::Ext`) continuam no caminho geral.
        if let Some(var) = self.info(expr).and_then(|info| info.appl_var) {
            if !c.may_bind(var) {
                if let Some(slot) = self.info(var).and_then(|info| info.var_slot) {
                    if let Some(Some(value)) = s0.value_at(slot as usize) {
                        match &value {
                            Value::Ext(_) => {}
                            _ => return Ok(value),
                        }
                    }
                }
            }
        }
        let appl = self.sema.op_appl(expr);
        let args = &appl.operands;
        let op_node = appl.operator;
        let mut opcode = self.op_code_of(op_node);
        if opcode == 0 {
            let mut val = self.lookup_in_state(op_node, c, s0, eval_control::is_primed(control));
            if let Obj::Value(value) = &val {
                if let Some(lazy) = LazyValue::of(value) {
                    let (lexpr, lcon) = (lazy.expr, lazy.con.clone());
                    let evaluated = match s1 {
                        None => self.eval(lexpr, &lcon, s0, None, control)?,
                        Some(next) => {
                            if lazy.is_uncachable() || eval_control::is_enabled(control) {
                                self.eval(lexpr, &lcon, s0, Some(next), control)?
                            } else {
                                match lazy.get_value() {
                                    Some(stored) => stored,
                                    None => {
                                        let res =
                                            self.eval(lexpr, &lcon, s0, Some(next), control)?;
                                        let level = self.sema.node(lexpr).lvl.level;
                                        if (eval_control::is_init(control)
                                            && level <= CONSTANT_LEVEL)
                                            || (!eval_control::is_init(control)
                                                && level <= VARIABLE_LEVEL)
                                        {
                                            lazy.set_value(res.clone());
                                        }
                                        res
                                    }
                                }
                            }
                        }
                    };
                    val = Obj::Value(evaluated);
                }
            }
            let mut res: Option<Value> = None;
            match &val {
                Obj::Node(node) if self.is_op_def(*node) => {
                    if let Some(value) = self.eval_compiled(*node, args, c, s0, s1, control)? {
                        return Ok(value);
                    }
                    opcode = self.op_code_of(*node);
                    if opcode == 0 {
                        let c1 = self.get_op_context(*node, args, c, true);
                        let body = self.op_body(*node);
                        res = Some(self.eval(body, &c1, s0, s1, control)?);
                    }
                }
                Obj::Value(value) => {
                    let mut result = value.clone();
                    if args.is_empty() {
                        if MethodValue::of(value).is_some() {
                            result = value.apply_args_with(&[], eval_control::CLEAR)?;
                        }
                    } else if value.is_op_value() {
                        result = self.apply_op_value(value, args, c, s0, s1, control)?;
                    }
                    res = Some(result);
                }
                Obj::Node(node) if self.thm_body(*node).is_some() => {
                    let c1 = self.get_thm_op_context(*node, args, c, true);
                    let body = self.thm_body(*node).expect("ThmOrAssumpDefNode");
                    return self.eval(body, &c1, s0, s1, control);
                }
                Obj::Node(_) => {
                    return fail_params(
                        ec::TLC_CONFIG_UNDEFINED_OR_NO_OPERATOR,
                        &[self.sema.name(op_node).to_string(), self.node_text(expr)],
                    )
                }
            }
            if opcode == 0 {
                return Ok(res.expect("o operador resolvido tem resultado"));
            }
        }
        self.eval_builtin(opcode, expr, c, s0, s1, control)
    }

    /// `OpValue.eval(tool, args, c, s0, s1, control)`: avalia os argumentos e aplica o operador.
    pub(super) fn apply_op_value(
        &self,
        value: &Value,
        args: &[Nid],
        c: &Context,
        s0: &State,
        s1: Option<&State>,
        control: i32,
    ) -> VResult<Value> {
        if let (2, Some(method)) = (args.len(), MethodValue::of(value)) {
            if method.has_fast_binary() {
                let left = self.eval(args[0], c, s0, s1, control)?;
                let right = self.eval(args[1], c, s0, s1, control)?;
                return match method.fast_binary(&left, &right) {
                    Some(result) => Ok(result),
                    None => value.apply_args_with(&[left, right], control),
                };
            }
        }
        let mut arg_vals = Vec::with_capacity(args.len());
        for arg in args {
            arg_vals.push(self.eval(*arg, c, s0, s1, control)?);
        }
        value.apply_args_with(&arg_vals, control)
    }

    /// O `switch (opcode)` de `evalAppl`: os operadores embutidos.
    fn eval_builtin(
        &self,
        opcode: i32,
        expr: Nid,
        c: &Context,
        s0: &State,
        s1: Option<&State>,
        control: i32,
    ) -> VResult<Value> {
        match opcode {
            OPCODE_BC | OPCODE_BE | OPCODE_BF | OPCODE_CASE | OPCODE_CP | OPCODE_SE
            | OPCODE_SOA | OPCODE_SOR | OPCODE_SOF | OPCODE_SSO | OPCODE_SUBSET | OPCODE_UNION
            | OPCODE_SETDIFF | OPCODE_CAP | OPCODE_CUP => {
                self.eval_set_op(opcode, expr, c, s0, s1, control)
            }
            OPCODE_EXC | OPCODE_FA | OPCODE_FC | OPCODE_NRFS | OPCODE_RFS | OPCODE_RC
            | OPCODE_RS | OPCODE_TUP | OPCODE_DOMAIN => {
                self.eval_function_op(opcode, expr, c, s0, s1, control)
            }
            _ => self.eval_logic_op(opcode, expr, c, s0, s1, control),
        }
    }
}
