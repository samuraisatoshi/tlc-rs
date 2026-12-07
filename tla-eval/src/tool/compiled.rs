//! O IR do caminho compilado da v2 (card CD-TLARS-031): uma árvore pequena, montada uma vez por
//! operador puro, avaliada sem `eval`/`lookup` por nó. Qualquer coisa fora da classe devolve `None`
//! e o chamador reexecuta o caminho genérico; o IR nunca produz erro por conta própria.

use tla_sema::ast::*;
use tla_sema::graph::{Data, Nid};
use tla_value::error::VResult;
use tla_value::Value;

use crate::context::Context;
use crate::obj::Obj;
use crate::opcode::*;
use crate::state::State;
use crate::tool::{ir_stats, ToolInner};
use crate::values::MethodValue;

/// A árvore compilada. `Param(n)` é o n-ésimo parâmetro formal do operador.
#[derive(Debug, Clone)]
pub(crate) enum Ir {
    Param(usize),
    Int(i32),
    Add(Box<Ir>, Box<Ir>),
    Sub(Box<Ir>, Box<Ir>),
    Mul(Box<Ir>, Box<Ir>),
    Mod(Box<Ir>, Box<Ir>),
    Div(Box<Ir>, Box<Ir>),
    Lt(Box<Ir>, Box<Ir>),
    Le(Box<Ir>, Box<Ir>),
    Gt(Box<Ir>, Box<Ir>),
    Geq(Box<Ir>, Box<Ir>),
    Eq(Box<Ir>, Box<Ir>),
    Neq(Box<Ir>, Box<Ir>),
    And(Box<Ir>, Box<Ir>),
    Or(Box<Ir>, Box<Ir>),
    Implies(Box<Ir>, Box<Ir>),
    Equiv(Box<Ir>, Box<Ir>),
    Not(Box<Ir>),
    If(Box<Ir>, Box<Ir>, Box<Ir>),
    Forall {
        lo: Box<Ir>,
        hi: Box<Ir>,
        body: Box<Ir>,
    },
    Exists {
        lo: Box<Ir>,
        hi: Box<Ir>,
        body: Box<Ir>,
    },
}

impl Ir {
    /// Avalia com o ambiente dos parâmetros; `None` quando algum valor não é `Int`/`Bool` ou
    /// quando a operação sairia da classe (divisor de `%` não positivo, divisão por zero,
    /// estouro, comparação que a função nativa teria de decidir).
    pub(crate) fn eval(&self, env: &mut Vec<Value>) -> Option<Value> {
        match self {
            Ir::Param(index) => match env.get(*index)? {
                value @ (Value::Int(_) | Value::Bool(_)) => Some(value.clone()),
                _ => None,
            },
            Ir::Int(value) => Some(Value::Int(*value)),
            Ir::Add(a, b) => ints(a, b, env, |x, y| x.checked_add(y).map(Value::Int)),
            Ir::Sub(a, b) => ints(a, b, env, |x, y| x.checked_sub(y).map(Value::Int)),
            Ir::Mul(a, b) => ints(a, b, env, |x, y| x.checked_mul(y).map(Value::Int)),
            Ir::Mod(a, b) => {
                let (x, y) = (int(a, env)?, int(b, env)?);
                if y <= 0 {
                    return None;
                }
                let remainder = x.wrapping_rem(y);
                Some(Value::Int(if remainder < 0 {
                    remainder + y
                } else {
                    remainder
                }))
            }
            Ir::Div(a, b) => {
                let (x, y) = (int(a, env)?, int(b, env)?);
                if y == 0 {
                    return None;
                }
                let mut quotient = x.wrapping_div(y);
                if quotient < 0 && quotient.wrapping_mul(y) != x {
                    quotient -= 1;
                }
                Some(Value::Int(quotient))
            }
            Ir::Lt(a, b) => ints(a, b, env, |x, y| Some(Value::Bool(x < y))),
            Ir::Le(a, b) => ints(a, b, env, |x, y| Some(Value::Bool(x <= y))),
            Ir::Gt(a, b) => ints(a, b, env, |x, y| Some(Value::Bool(x > y))),
            Ir::Geq(a, b) => ints(a, b, env, |x, y| Some(Value::Bool(x >= y))),
            Ir::Eq(a, b) => bool_of(a.eval(env)?.equals(&b.eval(env)?).ok()?),
            Ir::Neq(a, b) => bool_of(!a.eval(env)?.equals(&b.eval(env)?).ok()?),
            Ir::And(a, b) => match bools(a, env)? {
                false => Some(Value::Bool(false)),
                true => Some(Value::Bool(bools(b, env)?)),
            },
            Ir::Or(a, b) => match bools(a, env)? {
                true => Some(Value::Bool(true)),
                false => Some(Value::Bool(bools(b, env)?)),
            },
            Ir::Implies(a, b) => match bools(a, env)? {
                false => Some(Value::Bool(true)),
                true => Some(Value::Bool(bools(b, env)?)),
            },
            Ir::Equiv(a, b) => bool_of(bools(a, env)? == bools(b, env)?),
            Ir::Not(a) => bool_of(!bools(a, env)?),
            Ir::If(cond, then, otherwise) => {
                if bools(cond, env)? {
                    then.eval(env)
                } else {
                    otherwise.eval(env)
                }
            }
            Ir::Forall { lo, hi, body } => {
                let (low, high) = (int(lo, env)?, int(hi, env)?);
                let mut value = low;
                while value <= high {
                    env.push(Value::Int(value));
                    let holds = bools(body, env);
                    env.pop();
                    if !holds? {
                        return Some(Value::Bool(false));
                    }
                    value = value.checked_add(1)?;
                }
                Some(Value::Bool(true))
            }
            Ir::Exists { lo, hi, body } => {
                let (low, high) = (int(lo, env)?, int(hi, env)?);
                let mut value = low;
                while value <= high {
                    env.push(Value::Int(value));
                    let holds = bools(body, env);
                    env.pop();
                    if holds? {
                        return Some(Value::Bool(true));
                    }
                    value = value.checked_add(1)?;
                }
                Some(Value::Bool(false))
            }
        }
    }
}

fn int(node: &Ir, env: &mut Vec<Value>) -> Option<i32> {
    match node.eval(env)? {
        Value::Int(value) => Some(value),
        _ => None,
    }
}

fn bools(node: &Ir, env: &mut Vec<Value>) -> Option<bool> {
    match node.eval(env)? {
        Value::Bool(value) => Some(value),
        _ => None,
    }
}

fn bool_of(value: bool) -> Option<Value> {
    Some(Value::Bool(value))
}

/// Aplica uma função de inteiros sobre dois nós; qualquer coisa fora de `Int` devolve `None`.
fn ints(
    a: &Ir,
    b: &Ir,
    env: &mut Vec<Value>,
    op: impl Fn(i32, i32) -> Option<Value>,
) -> Option<Value> {
    op(int(a, env)?, int(b, env)?)
}

/// Monta o IR de um corpo de operador puro; `None` quando o corpo não cabe na classe.
pub(crate) fn compile(tool: &ToolInner, body: Nid, params: &[Nid]) -> Option<Ir> {
    compile_node(tool, body, params)
}

fn compile_node(tool: &ToolInner, node: Nid, params: &[Nid]) -> Option<Ir> {
    match &tool.sema.node(node).data {
        Data::Numeral(numeral) => numeral.image.parse::<i32>().ok().map(Ir::Int),
        Data::OpAppl(appl) => {
            let args = &appl.operands;
            let operator = appl.operator;
            if args.is_empty() {
                if let Some(index) = params.iter().position(|param| *param == operator) {
                    return Some(Ir::Param(index));
                }
            }
            let opcode = tool.op_code_of(operator);
            let compiled = |index: usize| compile_node(tool, args[index], params);
            let binary = |make: fn(Box<Ir>, Box<Ir>) -> Ir| {
                Some(make(Box::new(compiled(0)?), Box::new(compiled(1)?)))
            };
            match opcode {
                OPCODE_LAND if args.len() == 2 => binary(Ir::And),
                OPCODE_LOR if args.len() == 2 => binary(Ir::Or),
                OPCODE_IMPLIES if args.len() == 2 => binary(Ir::Implies),
                OPCODE_EQUIV if args.len() == 2 => binary(Ir::Equiv),
                OPCODE_EQ if args.len() == 2 => binary(Ir::Eq),
                OPCODE_NOTEQ if args.len() == 2 => binary(Ir::Neq),
                OPCODE_LNOT if args.len() == 1 => Some(Ir::Not(Box::new(compiled(0)?))),
                OPCODE_NEG if args.len() == 1 => {
                    Some(Ir::Sub(Box::new(Ir::Int(0)), Box::new(compiled(0)?)))
                }
                OPCODE_ITE if args.len() == 3 => Some(Ir::If(
                    Box::new(compiled(0)?),
                    Box::new(compiled(1)?),
                    Box::new(compiled(2)?),
                )),
                OPCODE_BF | OPCODE_BE if args.len() == 1 => {
                    let (lo, hi) = tool.standard_range(*appl.ranges.first()?)?;
                    let symbols = appl.bounded_bound_symbols.as_ref()?;
                    let tuple_ors = appl.tuple_ors.as_ref()?;
                    if symbols.len() != 1
                        || symbols[0].len() != 1
                        || tuple_ors.len() != 1
                        || tuple_ors[0]
                    {
                        return None;
                    }
                    let lo = compile_node(tool, lo, params)?;
                    let hi = compile_node(tool, hi, params)?;
                    let mut inner = params.to_vec();
                    inner.push(symbols[0][0]);
                    let body = compile_node(tool, args[0], &inner)?;
                    Some(if opcode == OPCODE_BF {
                        Ir::Forall {
                            lo: Box::new(lo),
                            hi: Box::new(hi),
                            body: Box::new(body),
                        }
                    } else {
                        Ir::Exists {
                            lo: Box::new(lo),
                            hi: Box::new(hi),
                            body: Box::new(body),
                        }
                    })
                }
                0 if args.len() == 2 => {
                    let Obj::Value(value) = tool.lookup(operator, &Context::empty(), false) else {
                        return None;
                    };
                    let method = MethodValue::of(&value)?;
                    match fast_of(method.signature)? {
                        Fast::Add => binary(Ir::Add),
                        Fast::Sub => binary(Ir::Sub),
                        Fast::Mul => binary(Ir::Mul),
                        Fast::Mod => binary(Ir::Mod),
                        Fast::Div => binary(Ir::Div),
                        Fast::Lt => binary(Ir::Lt),
                        Fast::Le => binary(Ir::Le),
                        Fast::Gt => binary(Ir::Gt),
                        Fast::Geq => binary(Ir::Geq),
                    }
                }
                _ => None,
            }
        }
        _ => None,
    }
}

#[derive(Clone, Copy)]
enum Fast {
    Add,
    Sub,
    Mul,
    Mod,
    Div,
    Lt,
    Le,
    Gt,
    Geq,
}

fn fast_of(signature: &str) -> Option<Fast> {
    let rest = &signature[signature.find("tlc2.module.")? + "tlc2.module.".len()..];
    let (module, method) = rest.split_once('.')?;
    if module != "Naturals" && module != "Integers" {
        return None;
    }
    Some(match method.split('(').next()? {
        "Plus" => Fast::Add,
        "Minus" => Fast::Sub,
        "Times" => Fast::Mul,
        "Mod" => Fast::Mod,
        "Divide" => Fast::Div,
        "LT" => Fast::Lt,
        "LE" => Fast::Le,
        "GT" => Fast::Gt,
        "GEQ" => Fast::Geq,
        _ => return None,
    })
}

impl ToolInner {
    /// Avalia um operador puro usado como predicado no caminho de `next`: só quando o IR existe,
    /// o corpo é de nível de estado (≤ 1, sem linha) e os argumentos são leituras puras.
    pub(crate) fn eval_compiled_predicate(
        &self,
        op: Nid,
        args: &[Nid],
        c: &Context,
        s0: &State,
        s1: Option<&State>,
        control: i32,
    ) -> VResult<Option<bool>> {
        let stats = ir_stats::enabled();
        if stats {
            ir_stats::count_predicate();
        }
        let Some(info) = self.info(op) else {
            if stats {
                ir_stats::attempt();
                ir_stats::miss(op, ir_stats::MISS_NO_INFO);
            }
            return Ok(None);
        };
        if info.compiled.is_none() {
            if stats {
                ir_stats::attempt();
                ir_stats::miss(op, not_compiled_reason(self, op));
            }
            return Ok(None);
        }
        if self.sema.node(info.op_body).lvl.level > 1 {
            if stats {
                ir_stats::attempt();
                ir_stats::miss(op, ir_stats::MISS_LEVEL);
            }
            return Ok(None);
        }
        match self.eval_compiled(op, args, c, s0, s1, control)? {
            Some(Value::Bool(flag)) => Ok(Some(flag)),
            _ => Ok(None),
        }
    }

    /// Avalia o operador `op` pelo IR quando os argumentos são leituras puras de valor e o corpo
    /// cabe na classe; `None` manda o chamador seguir pelo caminho genérico.
    pub(crate) fn eval_compiled(
        &self,
        op: Nid,
        args: &[Nid],
        c: &Context,
        s0: &State,
        s1: Option<&State>,
        control: i32,
    ) -> VResult<Option<Value>> {
        let stats = ir_stats::enabled();
        if stats {
            ir_stats::attempt();
        }
        let Some(info) = self.info(op) else {
            if stats {
                ir_stats::miss(op, ir_stats::MISS_NO_INFO);
            }
            return Ok(None);
        };
        let Some(ir) = info.compiled.as_ref() else {
            if stats {
                ir_stats::miss(op, not_compiled_reason(self, op));
            }
            return Ok(None);
        };
        let params = self.sema.op_def(op).params.as_deref().unwrap_or(&[]);
        if args.len() != params.len() {
            if stats {
                ir_stats::miss(op, ir_stats::MISS_ARITY);
            }
            return Ok(None);
        }
        for arg in args {
            if !pure_argument(self, *arg) {
                if stats {
                    ir_stats::miss(op, ir_stats::MISS_IMPURE_ARG);
                }
                return Ok(None);
            }
        }
        let mut env = Vec::with_capacity(args.len());
        for arg in args {
            match self.eval(*arg, c, s0, s1, control)? {
                value @ (Value::Int(_) | Value::Bool(_)) => env.push(value),
                _ => {
                    if stats {
                        ir_stats::miss(op, ir_stats::MISS_NON_SCALAR_ARG);
                    }
                    return Ok(None);
                }
            }
        }
        match ir.eval(&mut env) {
            Some(value) => {
                if stats {
                    ir_stats::hit();
                }
                Ok(Some(value))
            }
            None => {
                if stats {
                    ir_stats::miss(op, ir_stats::MISS_BAIL);
                }
                Ok(None)
            }
        }
    }
}

/// Por que `NodeInfo::compiled` está vazio: operador sem parâmetros, ou corpo fora da classe.
fn not_compiled_reason(tool: &ToolInner, op: Nid) -> usize {
    if tool.sema.kind(op) == USER_DEFINED_OP_KIND && tool.sema.op_def(op).params.is_none() {
        ir_stats::MISS_NULLARY
    } else {
        ir_stats::MISS_BODY
    }
}

/// Uma leitura que não pode falhar nem ter efeito: numeral ou nome de variável, constante,
/// parâmetro formal ou símbolo ligado.
fn pure_argument(tool: &ToolInner, node: Nid) -> bool {
    match &tool.sema.node(node).data {
        Data::Numeral(_) => true,
        Data::OpAppl(appl) if appl.operands.is_empty() => matches!(
            tool.sema.kind(appl.operator),
            VARIABLE_DECL_KIND | CONSTANT_DECL_KIND | FORMAL_PARAM_KIND | BOUND_SYMBOL_KIND
        ),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(node: &Ir, env: &mut Vec<Value>) -> Option<Value> {
        node.eval(env)
    }

    fn assert_int(result: Option<Value>, expected: i32) {
        match result {
            Some(Value::Int(value)) => assert_eq!(value, expected),
            other => panic!("esperava Int({expected}), veio {other:?}"),
        }
    }

    fn assert_bool(result: Option<Value>, expected: bool) {
        match result {
            Some(Value::Bool(value)) => assert_eq!(value, expected),
            other => panic!("esperava Bool({expected}), veio {other:?}"),
        }
    }

    fn assert_bail(result: Option<Value>) {
        assert!(result.is_none(), "esperava bail, veio {result:?}");
    }

    #[test]
    fn arithmetic_and_comparisons_on_parameters() {
        let ir = Ir::Lt(
            Box::new(Ir::Add(Box::new(Ir::Param(0)), Box::new(Ir::Int(1)))),
            Box::new(Ir::Mul(Box::new(Ir::Param(1)), Box::new(Ir::Int(2)))),
        );
        assert_bool(eval(&ir, &mut vec![Value::Int(1), Value::Int(1)]), false);
        assert_bool(eval(&ir, &mut vec![Value::Int(1), Value::Int(2)]), true);
        assert_bool(eval(&ir, &mut vec![Value::Int(5), Value::Int(1)]), false);
        assert_bail(eval(&ir, &mut vec![Value::Bool(true), Value::Int(1)]));
    }

    #[test]
    fn modulo_and_division_match_the_native_rules() {
        let modulo = Ir::Mod(Box::new(Ir::Param(0)), Box::new(Ir::Param(1)));
        assert_int(eval(&modulo, &mut vec![Value::Int(7), Value::Int(3)]), 1);
        assert_int(eval(&modulo, &mut vec![Value::Int(-1), Value::Int(3)]), 2);
        assert_bail(eval(&modulo, &mut vec![Value::Int(7), Value::Int(0)]));
        assert_bail(eval(&modulo, &mut vec![Value::Int(7), Value::Int(-3)]));

        let divide = Ir::Div(Box::new(Ir::Param(0)), Box::new(Ir::Param(1)));
        assert_int(eval(&divide, &mut vec![Value::Int(7), Value::Int(2)]), 3);
        assert_int(eval(&divide, &mut vec![Value::Int(-7), Value::Int(2)]), -4);
        assert_bail(eval(&divide, &mut vec![Value::Int(7), Value::Int(0)]));
    }

    #[test]
    fn forall_and_exists_over_a_range() {
        let forall = |dividend: i32| {
            let body = Ir::Neq(
                Box::new(Ir::Mod(Box::new(Ir::Int(dividend)), Box::new(Ir::Param(0)))),
                Box::new(Ir::Int(0)),
            );
            Ir::Forall {
                lo: Box::new(Ir::Int(2)),
                hi: Box::new(Ir::Int(3)),
                body: Box::new(body),
            }
        };
        // 4 % 2 = 0, então o forall falha; 5 % 2 = 1 e 5 % 3 = 2, então vale.
        assert_bool(eval(&forall(4), &mut vec![]), false);
        assert_bool(eval(&forall(5), &mut vec![]), true);

        let exists = |dividend: i32| {
            let body = Ir::Eq(
                Box::new(Ir::Mod(Box::new(Ir::Int(dividend)), Box::new(Ir::Param(0)))),
                Box::new(Ir::Int(0)),
            );
            Ir::Exists {
                lo: Box::new(Ir::Int(2)),
                hi: Box::new(Ir::Int(3)),
                body: Box::new(body),
            }
        };
        assert_bool(eval(&exists(4), &mut vec![]), true);
        // 25 e 35 não são divisíveis por 2 nem por 3.
        assert_bool(eval(&exists(25), &mut vec![]), false);
    }

    #[test]
    fn booleans_short_circuit_and_if_selects() {
        let and = Ir::And(Box::new(Ir::Param(0)), Box::new(Ir::Param(0)));
        assert_bool(eval(&and, &mut vec![Value::Bool(true)]), true);
        assert_bool(eval(&and, &mut vec![Value::Bool(false)]), false);
        let if_node = Ir::If(
            Box::new(Ir::Param(0)),
            Box::new(Ir::Int(1)),
            Box::new(Ir::Int(2)),
        );
        assert_int(eval(&if_node, &mut vec![Value::Bool(true)]), 1);
        assert_int(eval(&if_node, &mut vec![Value::Bool(false)]), 2);
    }
}
