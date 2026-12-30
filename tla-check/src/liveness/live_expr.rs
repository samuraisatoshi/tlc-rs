//! `LiveExprNode` e subclasses: fórmulas de liveness e transformações sintáticas.
//!
//! Derivado de `tlc2/tool/liveness/LiveExprNode.java` e `LN*.java`, tag v1.7.4. Licença MIT: NOTICE.

use std::fmt;

use tla_eval::context::Context;
use tla_sema::graph::Nid;

#[derive(Debug, Clone)]
pub enum LiveExpr {
    Bool(bool),
    Conj(Vec<LiveExpr>),
    Disj(Vec<LiveExpr>),
    Neg(Box<LiveExpr>),
    All(Box<LiveExpr>),
    Even(Box<LiveExpr>),
    /// Folha de estado com o tag de ocorrência (0 quando ainda não etiquetada) e o subscrito
    /// de `ENABLED`/`WF`/`SF`, que restringe as variáveis que a ação pode mudar.
    State(Nid, Context, u32, Option<Nid>),
    StateEnabled(Nid, Context, u32, Option<Nid>),
    Next(Nid, Context),
    NextExpr(Box<LiveExpr>),
    Action(Nid, Context, u32, Option<Nid>),
}

impl PartialEq for LiveExpr {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (LiveExpr::Bool(left), LiveExpr::Bool(right)) => left == right,
            (LiveExpr::Conj(left), LiveExpr::Conj(right))
            | (LiveExpr::Disj(left), LiveExpr::Disj(right)) => left == right,
            (LiveExpr::Neg(left), LiveExpr::Neg(right))
            | (LiveExpr::All(left), LiveExpr::All(right))
            | (LiveExpr::Even(left), LiveExpr::Even(right))
            | (LiveExpr::NextExpr(left), LiveExpr::NextExpr(right)) => left == right,
            (LiveExpr::State(left, _, left_tag, _), LiveExpr::State(right, _, right_tag, _))
            | (
                LiveExpr::StateEnabled(left, _, left_tag, _),
                LiveExpr::StateEnabled(right, _, right_tag, _),
            )
            | (LiveExpr::Action(left, _, left_tag, _), LiveExpr::Action(right, _, right_tag, _)) => {
                leaf_eq(*left, *left_tag, *right, *right_tag)
            }
            (LiveExpr::Next(left, ..), LiveExpr::Next(right, ..)) => left == right,
            _ => false,
        }
    }
}

impl Eq for LiveExpr {}

/// O tag identifica a ocorrência: é o que o `tagExpr` do jar usa para distinguir duas folhas do
/// mesmo nó sob bindings diferentes. Sem etiqueta (0), a comparação cai no nó, como antes.
fn leaf_eq(left: Nid, left_tag: u32, right: Nid, right_tag: u32) -> bool {
    if left_tag != 0 && right_tag != 0 {
        left_tag == right_tag
    } else {
        left == right
    }
}

impl LiveExpr {
    pub fn level(&self) -> i32 {
        match self {
            LiveExpr::Bool(_) => 0,
            LiveExpr::State(..) | LiveExpr::StateEnabled(..) => 1,
            LiveExpr::Next(..) | LiveExpr::NextExpr(_) | LiveExpr::Action(..) => 2,
            LiveExpr::All(_) | LiveExpr::Even(_) => 3,
            LiveExpr::Neg(body) => body.level(),
            LiveExpr::Conj(items) | LiveExpr::Disj(items) => {
                items.iter().map(LiveExpr::level).max().unwrap_or(0)
            }
        }
    }

    /// `tagExpr`: numera as folhas em pré-ordem, na mesma travessia do jar.
    pub fn tag_expr(&mut self, next: &mut u32) {
        match self {
            LiveExpr::Bool(_) | LiveExpr::Next(..) => {}
            LiveExpr::Conj(items) | LiveExpr::Disj(items) => {
                for item in items {
                    item.tag_expr(next);
                }
            }
            LiveExpr::Neg(body)
            | LiveExpr::All(body)
            | LiveExpr::Even(body)
            | LiveExpr::NextExpr(body) => body.tag_expr(next),
            LiveExpr::State(_, _, tag, _)
            | LiveExpr::StateEnabled(_, _, tag, _)
            | LiveExpr::Action(_, _, tag, _) => {
                *tag = *next;
                *next += 1;
            }
        }
    }

    pub fn contain_action(&self) -> bool {
        match self {
            LiveExpr::Action(..) => true,
            LiveExpr::Bool(_)
            | LiveExpr::State(..)
            | LiveExpr::StateEnabled(..)
            | LiveExpr::Next(..) => false,
            LiveExpr::Neg(body)
            | LiveExpr::All(body)
            | LiveExpr::Even(body)
            | LiveExpr::NextExpr(body) => body.contain_action(),
            LiveExpr::Conj(items) | LiveExpr::Disj(items) => {
                items.iter().any(LiveExpr::contain_action)
            }
        }
    }

    /// `extractPromises`: só `<>` é promessa; os demais nós apenas descem na árvore.
    pub fn extract_promises(&self, out: &mut Vec<LiveExpr>) {
        match self {
            LiveExpr::Bool(_)
            | LiveExpr::State(..)
            | LiveExpr::StateEnabled(..)
            | LiveExpr::Next(..)
            | LiveExpr::Action(..) => {}
            LiveExpr::Even(body) => {
                if !out.contains(self) {
                    out.push(self.clone());
                }
                body.extract_promises(out);
            }
            LiveExpr::All(body) | LiveExpr::Neg(body) | LiveExpr::NextExpr(body) => {
                body.extract_promises(out);
            }
            LiveExpr::Conj(items) | LiveExpr::Disj(items) => {
                for item in items {
                    item.extract_promises(out);
                }
            }
        }
    }

    pub fn to_nnf(&self) -> LiveExpr {
        match self {
            LiveExpr::Conj(items) => LiveExpr::Conj(items.iter().map(LiveExpr::to_nnf).collect()),
            LiveExpr::Disj(items) => LiveExpr::Disj(items.iter().map(LiveExpr::to_nnf).collect()),
            LiveExpr::Neg(body) => body.push_neg(),
            LiveExpr::All(body) => LiveExpr::All(Box::new(body.to_nnf())),
            LiveExpr::Even(body) => LiveExpr::Even(Box::new(body.to_nnf())),
            LiveExpr::NextExpr(body) => LiveExpr::NextExpr(Box::new(body.to_nnf())),
            leaf => leaf.clone(),
        }
    }

    pub fn push_neg(&self) -> LiveExpr {
        match self {
            LiveExpr::Bool(value) => LiveExpr::Bool(!value),
            LiveExpr::Conj(items)
                if items.len() == 2 && items[0].level() <= 1 && items[1].level() > 1 =>
            {
                LiveExpr::Disj(vec![
                    items[0].push_neg(),
                    LiveExpr::Conj(vec![items[0].to_nnf(), items[1].push_neg()]),
                ])
            }
            LiveExpr::Conj(items) => LiveExpr::Disj(push_neg_all(items)),
            LiveExpr::Disj(items) => LiveExpr::Conj(push_neg_all(items)),
            LiveExpr::Neg(body) => body.to_nnf(),
            LiveExpr::All(body) => LiveExpr::Even(Box::new(body.push_neg())),
            LiveExpr::Even(body) => LiveExpr::All(Box::new(body.push_neg())),
            LiveExpr::NextExpr(_) => LiveExpr::Neg(Box::new(self.to_nnf())),
            leaf => LiveExpr::Neg(Box::new(leaf.clone())),
        }
    }

    pub fn simplify(&self) -> LiveExpr {
        match self {
            LiveExpr::Conj(items) => {
                let mut out = Vec::new();
                for item in items {
                    match item.simplify() {
                        LiveExpr::Bool(false) => return LiveExpr::Bool(false),
                        LiveExpr::Bool(true) => {}
                        other => push_flat(&mut out, other, false),
                    }
                }
                junction(out, false)
            }
            LiveExpr::Disj(items) => {
                let mut out = Vec::new();
                for item in items {
                    match item.simplify() {
                        LiveExpr::Bool(true) => return LiveExpr::Bool(true),
                        LiveExpr::Bool(false) => {}
                        other => push_flat(&mut out, other, true),
                    }
                }
                junction(out, true)
            }
            LiveExpr::Neg(body) => match body.simplify() {
                LiveExpr::Bool(value) => LiveExpr::Bool(!value),
                other => LiveExpr::Neg(Box::new(other)),
            },
            LiveExpr::All(body) => match body.simplify() {
                LiveExpr::All(inner) => LiveExpr::All(inner),
                other => LiveExpr::All(Box::new(other)),
            },
            LiveExpr::Even(body) => match body.simplify() {
                LiveExpr::Even(inner) => LiveExpr::Even(inner),
                other => LiveExpr::Even(Box::new(other)),
            },
            LiveExpr::NextExpr(_) => self.clone(),
            leaf => leaf.clone(),
        }
    }

    pub fn flatten_single_junctions(&self) -> LiveExpr {
        match self {
            LiveExpr::Conj(items) => flatten_junction(items, false),
            LiveExpr::Disj(items) => flatten_junction(items, true),
            LiveExpr::Neg(body) => match body.flatten_single_junctions() {
                LiveExpr::Neg(inner) => *inner,
                other => LiveExpr::Neg(Box::new(other)),
            },
            LiveExpr::All(body) => LiveExpr::All(Box::new(body.flatten_single_junctions())),
            LiveExpr::Even(body) => LiveExpr::Even(Box::new(body.flatten_single_junctions())),
            LiveExpr::NextExpr(body) => {
                LiveExpr::NextExpr(Box::new(body.flatten_single_junctions()))
            }
            leaf => leaf.clone(),
        }
    }

    /// Junções com mais de dois filhos viram uma árvore binária balanceada.
    pub fn make_binary(&self) -> LiveExpr {
        match self {
            LiveExpr::Conj(items) => binary_junction(items, false),
            LiveExpr::Disj(items) => binary_junction(items, true),
            LiveExpr::Neg(body) => LiveExpr::Neg(Box::new(body.make_binary())),
            LiveExpr::All(body) => LiveExpr::All(Box::new(body.make_binary())),
            LiveExpr::Even(body) => LiveExpr::Even(Box::new(body.make_binary())),
            LiveExpr::NextExpr(body) => LiveExpr::NextExpr(Box::new(body.make_binary())),
            leaf => leaf.clone(),
        }
    }

    pub fn to_dnf(&self) -> LiveExpr {
        match self {
            LiveExpr::Conj(items) => {
                let mut products = vec![Vec::new()];
                let mut distributed = false;
                for item in items {
                    match item.to_dnf() {
                        LiveExpr::Disj(choices) => {
                            distributed = true;
                            let mut next = Vec::new();
                            for product in &products {
                                for choice in &choices {
                                    let mut product = product.clone();
                                    push_flat(&mut product, choice.clone(), false);
                                    next.push(product);
                                }
                            }
                            products = next;
                        }
                        LiveExpr::Conj(parts) => {
                            for product in &mut products {
                                product.extend(parts.clone());
                            }
                        }
                        other => {
                            for product in &mut products {
                                product.push(other.clone());
                            }
                        }
                    }
                }
                if distributed {
                    LiveExpr::Disj(products.into_iter().map(LiveExpr::Conj).collect())
                } else {
                    LiveExpr::Conj(products.into_iter().next().unwrap_or_default())
                }
            }
            LiveExpr::Disj(items) => {
                let mut flat = Vec::new();
                for item in items {
                    push_flat(&mut flat, item.to_dnf(), true);
                }
                let mut ordinary = Vec::new();
                let mut always_eventually = Vec::new();
                for item in flat {
                    match item {
                        LiveExpr::All(body) => match *body {
                            LiveExpr::Even(inner) => always_eventually.push(*inner),
                            other => ordinary.push(LiveExpr::All(Box::new(other))),
                        },
                        other => ordinary.push(other),
                    }
                }
                if !always_eventually.is_empty() {
                    let body = if always_eventually.len() == 1 {
                        always_eventually.pop().expect("um elemento")
                    } else {
                        LiveExpr::Disj(always_eventually)
                    };
                    ordinary.push(LiveExpr::All(Box::new(LiveExpr::Even(Box::new(body)))));
                }
                LiveExpr::Disj(ordinary)
            }
            LiveExpr::Neg(body) if !is_leaf(body) => body.push_neg().to_dnf(),
            _ => self.clone(),
        }
    }
}

fn is_leaf(expr: &LiveExpr) -> bool {
    matches!(
        expr,
        LiveExpr::Bool(_)
            | LiveExpr::State(..)
            | LiveExpr::StateEnabled(..)
            | LiveExpr::Next(..)
            | LiveExpr::Action(..)
    )
}

fn push_neg_all(items: &[LiveExpr]) -> Vec<LiveExpr> {
    items.iter().map(LiveExpr::push_neg).collect()
}

fn push_flat(out: &mut Vec<LiveExpr>, expr: LiveExpr, disjunction: bool) {
    match (disjunction, expr) {
        (false, LiveExpr::Conj(items)) | (true, LiveExpr::Disj(items)) => out.extend(items),
        (_, other) => out.push(other),
    }
}

fn junction(items: Vec<LiveExpr>, disjunction: bool) -> LiveExpr {
    if items.len() == 1 {
        return items.into_iter().next().expect("um elemento");
    }
    match (disjunction, items.is_empty()) {
        (false, true) => LiveExpr::Bool(true),
        (true, true) => LiveExpr::Bool(false),
        (false, false) => LiveExpr::Conj(items),
        (true, false) => LiveExpr::Disj(items),
    }
}

fn flatten_junction(items: &[LiveExpr], disjunction: bool) -> LiveExpr {
    let mut out = Vec::new();
    for item in items {
        push_flat(&mut out, item.flatten_single_junctions(), disjunction);
    }
    junction(out, disjunction)
}

fn binary_junction(items: &[LiveExpr], disjunction: bool) -> LiveExpr {
    if items.len() == 1 {
        return items[0].make_binary();
    }
    if items.is_empty() {
        return junction(Vec::new(), disjunction);
    }
    let mid = items.len() / 2;
    let left = binary_junction(&items[..mid], disjunction);
    let right = binary_junction(&items[mid..], disjunction);
    junction(vec![left, right], disjunction)
}

impl fmt::Display for LiveExpr {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LiveExpr::Bool(value) => write!(out, "{}", if *value { "TRUE" } else { "FALSE" }),
            LiveExpr::Conj(items) => fmt_junction(out, items, "/\\"),
            LiveExpr::Disj(items) => fmt_junction(out, items, "\\/"),
            LiveExpr::Neg(body) => write!(out, "-{body}"),
            LiveExpr::All(body) => write!(out, "[]{body}"),
            LiveExpr::Even(body) => write!(out, "<>{body}"),
            LiveExpr::State(node, ..) => write!(out, "<state {}>", node.0),
            LiveExpr::StateEnabled(node, ..) => write!(out, "<enabled {}>", node.0),
            LiveExpr::Next(node, ..) => write!(out, "<next {}>", node.0),
            LiveExpr::NextExpr(body) => write!(out, "(){body}"),
            LiveExpr::Action(node, ..) => write!(out, "<action {}>", node.0),
        }
    }
}

fn fmt_junction(out: &mut fmt::Formatter<'_>, items: &[LiveExpr], operator: &str) -> fmt::Result {
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            writeln!(out)?;
        }
        write!(out, "{operator} ({item})")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(value: u32) -> LiveExpr {
        LiveExpr::State(Nid(value), Context::empty(), 0, None)
    }

    #[test]
    fn push_neg_uses_temporal_duality() {
        let expr = LiveExpr::All(Box::new(LiveExpr::Even(Box::new(state(1)))));
        assert_eq!(
            expr.push_neg(),
            LiveExpr::Even(Box::new(LiveExpr::All(Box::new(LiveExpr::Neg(Box::new(
                state(1)
            ))))))
        );
    }

    #[test]
    fn push_neg_uses_de_morgan_on_a_conjunction() {
        assert_eq!(
            LiveExpr::Conj(vec![state(1), state(2)]).push_neg(),
            LiveExpr::Disj(vec![
                LiveExpr::Neg(Box::new(state(1))),
                LiveExpr::Neg(Box::new(state(2))),
            ])
        );
    }

    #[test]
    fn push_neg_removes_double_negation() {
        let single = LiveExpr::Neg(Box::new(state(1)));
        let double = LiveExpr::Neg(Box::new(single.clone()));
        assert_eq!(single.push_neg(), state(1));
        assert_eq!(double.to_nnf(), state(1));
        assert_eq!(double.push_neg(), single);
        assert_eq!(LiveExpr::Bool(true).push_neg(), LiveExpr::Bool(false));
    }

    #[test]
    fn simplify_drops_identities_and_flattens_junctions() {
        let expr = LiveExpr::Conj(vec![
            LiveExpr::Bool(true),
            LiveExpr::Conj(vec![state(1), state(2)]),
        ]);
        assert_eq!(expr.simplify(), LiveExpr::Conj(vec![state(1), state(2)]));
        assert_eq!(
            LiveExpr::Disj(vec![LiveExpr::Bool(false), state(3)]).simplify(),
            state(3)
        );
        assert_eq!(
            LiveExpr::Conj(vec![state(1), LiveExpr::Bool(false)]).simplify(),
            LiveExpr::Bool(false)
        );
    }

    #[test]
    fn make_binary_balances_four_operands() {
        let expr = LiveExpr::Conj(vec![state(1), state(2), state(3), state(4)]);
        assert_eq!(
            expr.make_binary(),
            LiveExpr::Conj(vec![
                LiveExpr::Conj(vec![state(1), state(2)]),
                LiveExpr::Conj(vec![state(3), state(4)]),
            ])
        );
    }

    #[test]
    fn to_dnf_distributes_conjunction_over_disjunction() {
        let expr = LiveExpr::Conj(vec![state(1), LiveExpr::Disj(vec![state(2), state(3)])]);
        assert_eq!(
            expr.to_dnf(),
            LiveExpr::Disj(vec![
                LiveExpr::Conj(vec![state(1), state(2)]),
                LiveExpr::Conj(vec![state(1), state(3)]),
            ])
        );
    }

    #[test]
    fn display_uses_the_java_junction_and_temporal_style() {
        let expr = LiveExpr::Conj(vec![
            state(1),
            LiveExpr::All(Box::new(LiveExpr::Even(Box::new(state(2))))),
        ]);
        assert_eq!(expr.to_string(), "/\\ (<state 1>)\n/\\ ([]<><state 2>)");
        assert_eq!(LiveExpr::Bool(false).to_string(), "FALSE");
    }

    #[test]
    fn levels_and_action_markers_match_the_java_hierarchy() {
        assert_eq!(LiveExpr::Bool(true).level(), 0);
        assert_eq!(state(1).level(), 1);
        assert_eq!(LiveExpr::Next(Nid(2), Context::empty()).level(), 2);
        assert_eq!(LiveExpr::Even(Box::new(state(1))).level(), 3);
        assert!(LiveExpr::Conj(vec![
            state(1),
            LiveExpr::Action(Nid(2), Context::empty(), 0, None)
        ])
        .contain_action());
        assert!(!state(1).contain_action());
    }

    #[test]
    fn extract_promises_keeps_each_eventually_once_in_closure_order() {
        let inner = LiveExpr::Even(Box::new(state(1)));
        let expr = LiveExpr::Conj(vec![
            LiveExpr::All(Box::new(inner.clone())),
            LiveExpr::Even(Box::new(LiveExpr::Conj(vec![state(2), inner.clone()]))),
            LiveExpr::Neg(Box::new(LiveExpr::Even(Box::new(state(3))))),
        ]);
        let mut promises = Vec::new();
        expr.extract_promises(&mut promises);
        assert_eq!(
            promises,
            vec![
                inner.clone(),
                LiveExpr::Even(Box::new(LiveExpr::Conj(vec![state(2), inner]))),
                LiveExpr::Even(Box::new(state(3))),
            ]
        );
        let mut leaves = Vec::new();
        state(1).extract_promises(&mut leaves);
        assert!(leaves.is_empty());
    }

    #[test]
    fn a_state_clone_keeps_its_context() {
        let context =
            Context::empty().cons(Nid(99), tla_eval::obj::Obj::Value(tla_value::Value::Int(7)));
        let leaf = LiveExpr::State(Nid(1), context, 0, None);
        let LiveExpr::State(_, context, _, _) = leaf.clone() else {
            panic!("folha errada");
        };
        assert!(matches!(
            context.lookup(Nid(99)),
            Some(tla_eval::obj::Obj::Value(tla_value::Value::Int(7)))
        ));
    }
}
