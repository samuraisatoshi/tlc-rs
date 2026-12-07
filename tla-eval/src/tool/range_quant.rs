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

    fn range_quantifier_parts(&self, domain: Nid, c: &Context) -> Option<(Nid, Nid)> {
        let (left, right) = self.standard_range(domain)?;
        let operator = self.sema.op_appl(domain).operator;
        let obj = c
            .lookup_ref(operator)
            .or_else(|| self.info(operator).and_then(|info| info.tail.as_ref()));
        match obj {
            Some(Obj::Value(method_value)) => {
                let method = MethodValue::of(method_value)?;
                if method.signature != NATURALS_DOT_DOT && method.signature != INTEGERS_DOT_DOT {
                    return None;
                }
                Some((left, right))
            }
            _ => {
                let Obj::Value(method_value) = self.lookup(operator, c, false) else {
                    return None;
                };
                let method = MethodValue::of(&method_value)?;
                if method.signature != NATURALS_DOT_DOT && method.signature != INTEGERS_DOT_DOT {
                    return None;
                }
                Some((left, right))
            }
        }
    }

    /// Visita os elementos de uma quantificação de uma faixa simples sem alocar `ContextEnumerator`
    /// e para quando `visit` devolve `true`.
    pub(crate) fn for_each_range_value(
        &self,
        expr: Nid,
        c: &Context,
        s0: &State,
        s1: Option<&State>,
        control: i32,
        mut visit: impl FnMut(Context) -> VResult<bool>,
    ) -> VResult<Option<bool>> {
        let quantifier = self.sema.op_appl(expr);
        if quantifier.ranges.len() != 1 {
            return Ok(None);
        }
        let Some(symbols) = quantifier.bounded_bound_symbols.as_ref() else {
            return Ok(None);
        };
        let Some(tuple_ors) = quantifier.tuple_ors.as_ref() else {
            return Ok(None);
        };
        if symbols.len() != 1 || tuple_ors.len() != 1 || tuple_ors[0] {
            return Ok(None);
        }
        let vars = &symbols[0];
        let domain = quantifier.ranges[0];
        if vars.len() == 1 {
            let symbol = vars[0];
            if let Some((left, right)) = self.range_quantifier_parts(domain, c) {
                let left = self.eval(left, c, s0, s1, control)?;
                let right = self.eval(right, c, s0, s1, control)?;
                if let (Value::Int(lower), Value::Int(upper)) = (&left, &right) {
                    for value in (*lower)..=(*upper) {
                        let c1 = c.cons(symbol, Obj::Value(Value::Int(value)));
                        if visit(c1)? {
                            return Ok(Some(true));
                        }
                    }
                    return Ok(Some(false));
                }
                let operator = self.sema.op_appl(domain).operator;
                if let Obj::Value(method_value) = self.lookup(operator, c, false) {
                    let _ = method_value.apply_args_with(&[left, right], control)?;
                }
                return Ok(None);
            }
            let bound_set = self.eval(domain, c, s0, s1, control)?;
            match &bound_set {
                Value::Interval(intv) => {
                    for value in intv.low..=intv.high {
                        if visit(c.cons(symbol, Obj::Value(Value::Int(value))))? {
                            return Ok(Some(true));
                        }
                    }
                    return Ok(Some(false));
                }
                Value::Set(set) => {
                    let _ = bound_set.elements()?;
                    for elem in set.normalized_elems()? {
                        if matches!(elem, Value::Null) {
                            break;
                        }
                        if visit(c.cons(symbol, Obj::Value(elem.clone())))? {
                            return Ok(Some(true));
                        }
                    }
                    return Ok(Some(false));
                }
                _ => {
                    if !bound_set.is_enumerable() {
                        return tla_value::error::fail(format!(
                            "TLC encountered a non-enumerable quantifier bound\n{}.\n{}",
                            bound_set.ppr()?,
                            self.node_text(domain)
                        ));
                    }
                    let mut elems = bound_set.elements()?.expect("enumerável");
                    while let Some(elem) = elems.next_element()? {
                        if visit(c.cons(symbol, Obj::Value(elem)))? {
                            return Ok(Some(true));
                        }
                    }
                    return Ok(Some(false));
                }
            }
        }
        if vars.len() == 2 {
            let (var0, var1) = (vars[0], vars[1]);
            let bound_set = self.eval(domain, c, s0, s1, control)?;
            match &bound_set {
                Value::Interval(intv) => {
                    for v1 in intv.low..=intv.high {
                        let c_outer = c.cons(var1, Obj::Value(Value::Int(v1)));
                        for v0 in intv.low..=intv.high {
                            if visit(c_outer.cons(var0, Obj::Value(Value::Int(v0))))? {
                                return Ok(Some(true));
                            }
                        }
                    }
                    return Ok(Some(false));
                }
                Value::Set(set) => {
                    let _ = bound_set.elements()?;
                    let elems = set.normalized_elems()?;
                    for elem1 in elems {
                        if matches!(elem1, Value::Null) {
                            break;
                        }
                        let c_outer = c.cons(var1, Obj::Value(elem1.clone()));
                        for elem0 in elems {
                            if matches!(elem0, Value::Null) {
                                break;
                            }
                            if visit(c_outer.cons(var0, Obj::Value(elem0.clone())))? {
                                return Ok(Some(true));
                            }
                        }
                    }
                    return Ok(Some(false));
                }
                _ => {
                    if !bound_set.is_enumerable() {
                        return tla_value::error::fail(format!(
                            "TLC encountered a non-enumerable quantifier bound\n{}.\n{}",
                            bound_set.ppr()?,
                            self.node_text(domain)
                        ));
                    }
                    let mut e0 = bound_set.elements()?.expect("enumerável");
                    let mut e1 = bound_set.elements()?.expect("enumerável");
                    let mut cur0 = e0.next_element()?;
                    let mut cur1 = e1.next_element()?;
                    if cur0.is_none() || cur1.is_none() {
                        return Ok(Some(false));
                    }
                    while let Some(v1) = cur1 {
                        let c_outer = c.cons(var1, Obj::Value(v1));
                        while let Some(v0) = cur0 {
                            if visit(c_outer.cons(var0, Obj::Value(v0)))? {
                                return Ok(Some(true));
                            }
                            cur0 = e0.next_element()?;
                        }
                        cur1 = e1.next_element()?;
                        if cur1.is_some() {
                            e0.reset()?;
                            cur0 = e0.next_element()?;
                        }
                    }
                    return Ok(Some(false));
                }
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;

    use tla_value::error::VResult;
    use tla_value::Fp64;

    use crate::lock::lock;
    use crate::spec::{construct, SpecSource};
    use crate::state::{State, StateMut};
    use crate::tool::StateFunctor;

    static SEQ: AtomicU64 = AtomicU64::new(0);

    struct Collect(Vec<State>);

    impl StateFunctor for Collect {
        fn add_state(&mut self, state: Arc<StateMut>) -> VResult<()> {
            self.0.push(State::Mut(state));
            Ok(())
        }
    }

    #[test]
    fn bounded_quantifiers_normalize_duplicate_set_bounds_without_skipping_or_panicking() {
        let id = SEQ.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("tlcrs-range-quant-{}-{id}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("mkdir");
        let spec_path = dir.join("QuantNorm.tla");
        let spec_body = "\
---- MODULE QuantNorm ----
EXTENDS Naturals
VARIABLE x
S == {1, 1, 2}
T == {2, 2, 1}
ASSUME \\A a \\in S : a \\in S
ASSUME \\A a, b \\in S : (a \\in S) /\\ (b \\in S)
ASSUME \\E a \\in T : (a \\in T) /\\ (a = 1)
ASSUME \\E a, b \\in T : (a \\in T) /\\ (a = 1) /\\ (b = 1)
Init == x = 1
Next == x' = x
Inv ==
  LET D == {x + 1, x + 1, x}
      E == {x + 1, x + 1, x}
  IN /\\ \\A a \\in D : a \\in D
     /\\ \\E a \\in D : (a \\in D) /\\ (a = 1)
     /\\ \\A a, b \\in E : (a \\in E) /\\ (b \\in E)
     /\\ \\E a, b \\in E : (a \\in E) /\\ (a = 1) /\\ (b = 1)
====
";
        std::fs::write(&spec_path, spec_body).expect("write spec");
        let source = SpecSource {
            spec_dir: dir.clone(),
            root_name: "QuantNorm".to_string(),
            config_text: "INIT Init\nNEXT Next\nINVARIANT Inv\n".to_string(),
            standard_modules: None,
        };
        let tool = construct(&source, Fp64::from_index(0).expect("fp64")).expect("construct");
        let assumptions = lock(&tool.spec).assumptions.clone();
        assert_eq!(assumptions.len(), 4);
        for expr in assumptions {
            assert!(tool.is_valid_expr(expr).expect("assume eval"));
        }
        let mut init = Collect(Vec::new());
        tool.get_init_states(&mut init).expect("init states");
        assert_eq!(init.0.len(), 1);
        let invariants = lock(&tool.spec).invariants.clone();
        assert_eq!(invariants.len(), 1);
        let empty = tool.empty_state();
        assert!(tool
            .is_valid(&invariants[0].0, &init.0[0], &empty)
            .expect("inv eval"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
