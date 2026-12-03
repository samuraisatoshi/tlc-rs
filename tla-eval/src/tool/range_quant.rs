//! Quantificação sobre o `..` padrão de `Naturals`, sem materializar o conjunto do intervalo.

use tla_sema::graph::{Data, Nid};
use tla_value::error::VResult;
use tla_value::Value;

use crate::context::Context;
use crate::obj::Obj;
use crate::state::State;
use crate::values::MethodValue;

use super::ToolInner;

const NATURALS_DOT_DOT: &str = "public static tlc2.value.impl.IntervalValue tlc2.module.Naturals.DotDot(tlc2.value.impl.IntValue,tlc2.value.impl.IntValue)";
const INTEGERS_DOT_DOT: &str = "public static tlc2.value.impl.IntervalValue tlc2.module.Integers.DotDot(tlc2.value.impl.IntValue,tlc2.value.impl.IntValue)";

impl ToolInner {
    /// Reconhece uma aplicação binária do `..` cuja definição tem origem no módulo `Naturals`.
    pub(crate) fn standard_range(&self, expr: Nid) -> Option<(Nid, Nid)> {
        let Data::OpAppl(appl) = &self.sema.node(expr).data else {
            return None;
        };
        let [left, right] = appl.operands.as_slice() else {
            return None;
        };
        let Data::OpDef(definition) = &self.sema.node(appl.operator).data else {
            return None;
        };
        if definition.sym.name.as_ref() != ".." {
            return None;
        }
        let origin = definition.sym.originally_defined_in;
        if origin.is_null() {
            return None;
        }
        let Data::Module(module) = &self.sema.node(origin).data else {
            return None;
        };
        if module.name.as_ref() != "Naturals" {
            return None;
        }
        Some((*left, *right))
    }

    fn range_quantifier_parts(&self, expr: Nid, c: &Context) -> Option<(Nid, Nid, Nid, Value)> {
        let quantifier = self.sema.op_appl(expr);
        if quantifier.ranges.len() != 1 {
            return None;
        }
        let symbols = quantifier.bounded_bound_symbols.as_ref()?;
        let tuple_ors = quantifier.tuple_ors.as_ref()?;
        if symbols.len() != 1 || symbols[0].len() != 1 || tuple_ors.len() != 1 || tuple_ors[0] {
            return None;
        }
        let domain = quantifier.ranges[0];
        let (left, right) = self.standard_range(domain)?;
        let operator = self.sema.op_appl(domain).operator;
        let Obj::Value(method_value) = self.lookup(operator, c, false) else {
            return None;
        };
        let method = MethodValue::of(&method_value)?;
        if method.signature != NATURALS_DOT_DOT && method.signature != INTEGERS_DOT_DOT {
            return None;
        }
        Some((left, right, symbols[0][0], method_value))
    }

    /// Visita os inteiros em ordem crescente e para quando `visit` devolve `true`.
    pub(crate) fn for_each_range_value(
        &self,
        expr: Nid,
        c: &Context,
        s0: &State,
        s1: Option<&State>,
        control: i32,
        mut visit: impl FnMut(Context) -> VResult<bool>,
    ) -> VResult<Option<bool>> {
        let Some((left, right, symbol, method_value)) = self.range_quantifier_parts(expr, c) else {
            return Ok(None);
        };
        let left = self.eval(left, c, s0, s1, control)?;
        let right = self.eval(right, c, s0, s1, control)?;
        let (Value::Int(lower), Value::Int(upper)) = (&left, &right) else {
            let _ = method_value.apply_args_with(&[left, right], control)?;
            return Ok(None);
        };
        for value in (*lower)..=(*upper) {
            let c1 = c.cons(symbol, Obj::Value(Value::Int(value)));
            if visit(c1)? {
                return Ok(Some(true));
            }
        }
        Ok(Some(false))
    }
}
