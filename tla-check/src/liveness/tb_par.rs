//! Partículas e triplas do tableau: um conjunto ordenado de fórmulas e a classificação alfa/beta.
//!
//! Derivado de `tlc2/tool/liveness/TBPar.java` e `TBTriple.java`, tag v1.7.4.

use std::fmt;

use super::LiveExpr;

mod particle_closure;

#[derive(Debug, Clone, Default)]
pub struct TBPar {
    items: Vec<LiveExpr>,
}

impl TBPar {
    pub fn new() -> TBPar {
        TBPar::default()
    }

    pub fn from_items(items: Vec<LiveExpr>) -> TBPar {
        let mut result = TBPar::new();
        for item in items {
            result.push_unique(item);
        }
        result
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn expr_at(&self, index: usize) -> &LiveExpr {
        &self.items[index]
    }

    pub fn member(&self, expr: &LiveExpr) -> bool {
        self.items.iter().any(|candidate| candidate == expr)
    }

    /// `contains` testa se `other` é subconjunto; `equals` compara por contenção mútua.
    pub fn contains(&self, other: &TBPar) -> bool {
        other.items.iter().all(|expr| self.member(expr))
    }

    pub fn equals(&self, other: &TBPar) -> bool {
        self.contains(other) && other.contains(self)
    }

    /// Mantém primeiro os elementos exclusivos de `self`, depois os de `other`.
    pub fn union(&self, other: &TBPar) -> TBPar {
        let mut result = TBPar::new();
        for item in &self.items {
            if !other.member(item) {
                result.push_unique(item.clone());
            }
        }
        for item in &other.items {
            result.push_unique(item.clone());
        }
        result
    }

    pub fn append(&self, expr: LiveExpr) -> TBPar {
        let mut result = self.clone();
        result.push_unique(expr);
        result
    }

    pub fn append2(&self, first: LiveExpr, second: LiveExpr) -> TBPar {
        self.append(first).append(second)
    }

    pub fn alpha_triples(&self) -> Vec<TBTriple> {
        let mut triples = Vec::new();
        for expr in &self.items {
            match expr {
                LiveExpr::All(body) => triples.push(TBTriple::new(
                    expr.clone(),
                    body.as_ref().clone(),
                    LiveExpr::NextExpr(Box::new(expr.clone())),
                )),
                LiveExpr::Conj(items) => triples.push(TBTriple::new(
                    expr.clone(),
                    items[0].clone(),
                    items[1].clone(),
                )),
                _ => {}
            }
        }
        triples
    }

    pub fn beta_triples(&self) -> Vec<TBTriple> {
        let mut triples = Vec::new();
        for expr in &self.items {
            match expr {
                LiveExpr::Even(body) => triples.push(TBTriple::new(
                    expr.clone(),
                    body.as_ref().clone(),
                    LiveExpr::NextExpr(Box::new(expr.clone())),
                )),
                LiveExpr::Disj(items) => triples.push(TBTriple::new(
                    expr.clone(),
                    items[0].clone(),
                    items[1].clone(),
                )),
                _ => {}
            }
        }
        triples
    }

    /// Usa a mesma pilha LIFO de `positiveClosure`: os filhos entram na ordem escrita.
    pub fn positive_closure(&self) -> TBPar {
        let mut pending = self.clone();
        let mut result = TBPar::new();
        while let Some(expr) = pending.items.pop() {
            match expr {
                LiveExpr::Neg(body) => pending.items.push(*body),
                LiveExpr::NextExpr(body) => {
                    result.items.push(LiveExpr::NextExpr(body.clone()));
                    pending.items.push(*body);
                }
                LiveExpr::Even(body) => {
                    result.items.push(LiveExpr::Even(body.clone()));
                    result
                        .items
                        .push(LiveExpr::NextExpr(Box::new(LiveExpr::Even(body.clone()))));
                    pending.items.push(*body);
                }
                LiveExpr::All(body) => {
                    result.items.push(LiveExpr::All(body.clone()));
                    result
                        .items
                        .push(LiveExpr::NextExpr(Box::new(LiveExpr::All(body.clone()))));
                    pending.items.push(*body);
                }
                LiveExpr::Conj(items) => {
                    for item in &items {
                        pending.items.push(item.clone());
                    }
                    result.items.push(LiveExpr::Conj(items));
                }
                LiveExpr::Disj(items) => {
                    for item in &items {
                        pending.items.push(item.clone());
                    }
                    result.items.push(LiveExpr::Disj(items));
                }
                LiveExpr::Bool(_)
                | LiveExpr::State(..)
                | LiveExpr::StateEnabled(..)
                | LiveExpr::Next(..)
                | LiveExpr::Action(..) => result.items.push(expr),
            }
        }
        result
    }

    pub fn is_locally_consistent(&self) -> bool {
        let mut positive = TBPar::new();
        let mut negative = TBPar::new();
        for expr in &self.items {
            match expr {
                LiveExpr::Bool(false) => return false,
                LiveExpr::Neg(body) if matches!(body.as_ref(), LiveExpr::Bool(true)) => {
                    return false;
                }
                LiveExpr::State(..) | LiveExpr::StateEnabled(..) | LiveExpr::Action(..) => {
                    positive.push_unique(expr.clone())
                }
                LiveExpr::Neg(body)
                    if matches!(
                        body.as_ref(),
                        LiveExpr::State(..) | LiveExpr::StateEnabled(..) | LiveExpr::Action(..)
                    ) =>
                {
                    negative.push_unique(body.as_ref().clone());
                }
                _ => {}
            }
        }
        positive.items.iter().all(|expr| !negative.member(expr))
    }

    pub fn is_fulfilling(&self, promise: &LiveExpr) -> bool {
        let LiveExpr::Even(body) = promise else {
            return false;
        };
        !self.member(promise) || self.member(body)
    }

    fn push_unique(&mut self, expr: LiveExpr) {
        if !self.member(&expr) {
            self.items.push(expr);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TBTriple {
    a: LiveExpr,
    b: LiveExpr,
    c: LiveExpr,
}

impl TBTriple {
    pub fn new(a: LiveExpr, b: LiveExpr, c: LiveExpr) -> TBTriple {
        TBTriple { a, b, c }
    }

    pub fn a(&self) -> &LiveExpr {
        &self.a
    }

    pub fn b(&self) -> &LiveExpr {
        &self.b
    }

    pub fn c(&self) -> &LiveExpr {
        &self.c
    }

    pub fn is_alpha(&self) -> bool {
        matches!(self.a, LiveExpr::Conj(_) | LiveExpr::All(_))
    }

    pub fn is_beta(&self) -> bool {
        matches!(self.a, LiveExpr::Disj(_) | LiveExpr::Even(_))
    }
}

impl fmt::Display for TBTriple {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "<{},\n {},\n {}>", self.a, self.b, self.c)
    }
}

#[derive(Debug, Clone, Default)]
pub struct TBParVec {
    particles: Vec<TBPar>,
}

impl TBParVec {
    pub fn new() -> TBParVec {
        TBParVec::default()
    }

    pub fn from_items(particles: Vec<TBPar>) -> TBParVec {
        TBParVec { particles }
    }

    pub fn len(&self) -> usize {
        self.particles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.particles.is_empty()
    }

    pub fn par_at(&self, index: usize) -> &TBPar {
        &self.particles[index]
    }

    pub fn contains(&self, particle: &TBPar) -> bool {
        self.particles
            .iter()
            .any(|candidate| particle.equals(candidate))
    }

    /// Mantém as partículas exclusivas de `self` antes de todas as de `other`.
    pub fn union(&self, other: &TBParVec) -> TBParVec {
        let mut particles = Vec::new();
        for particle in &self.particles {
            if !other.contains(particle) {
                particles.push(particle.clone());
            }
        }
        particles.extend(other.particles.iter().cloned());
        TBParVec { particles }
    }
}

#[cfg(test)]
mod tests {
    use tla_eval::context::Context;
    use tla_sema::graph::Nid;

    use super::*;

    fn state(value: u32) -> LiveExpr {
        LiveExpr::State(Nid(value), Context::empty(), 0, None)
    }

    fn triple(expr: LiveExpr) -> TBTriple {
        TBTriple::new(expr, state(10), state(11))
    }

    #[test]
    fn membership_containment_and_union_deduplicate_in_java_order() {
        let left = TBPar::from_items(vec![state(1), state(2)]);
        let right = TBPar::from_items(vec![state(3), state(1), state(3)]);
        assert!(left.member(&state(1)) && !left.member(&state(3)));
        assert!(left.contains(&TBPar::from_items(vec![state(2)])));
        assert!(!left.contains(&right));
        let union = left.union(&right);
        assert_eq!(union.len(), 3);
        assert_eq!(union.expr_at(0), &state(2));
        assert_eq!(union.expr_at(1), &state(3));
        assert_eq!(union.expr_at(2), &state(1));
    }

    #[test]
    fn equals_ignores_order() {
        let first = TBPar::from_items(vec![state(1), state(2)]);
        let second = TBPar::from_items(vec![state(2), state(1)]);
        assert!(first.equals(&second));
        assert!(!first.equals(&TBPar::from_items(vec![state(3)])));
    }

    #[test]
    fn append_and_append2_ignore_duplicates() {
        let set = TBPar::from_items(vec![state(1)]);
        assert_eq!(set.append(state(1)).len(), 1);
        let two = set.append2(state(2), state(3));
        assert_eq!(two.len(), 3);
        assert_eq!(two.append2(state(2), state(4)).len(), 4);
    }

    #[test]
    fn alpha_and_beta_depend_on_the_first_component() {
        assert!(triple(LiveExpr::Conj(vec![state(1)])).is_alpha());
        assert!(triple(LiveExpr::All(Box::new(state(1)))).is_alpha());
        assert!(triple(LiveExpr::Disj(vec![state(1)])).is_beta());
        assert!(triple(LiveExpr::Even(Box::new(state(1)))).is_beta());
        assert!(!triple(LiveExpr::Bool(true)).is_alpha());
        assert!(!triple(state(1)).is_beta());
    }

    #[test]
    fn triple_display_matches_the_java_shape() {
        let value = triple(LiveExpr::Bool(true));
        assert_eq!(value.to_string(), "<TRUE,\n <state 10>,\n <state 11>>");
        assert_eq!(value.a(), &LiveExpr::Bool(true));
        assert_eq!(value.b(), &state(10));
        assert_eq!(value.c(), &state(11));
    }
    #[test]
    fn positive_closure_uses_the_java_stack_order() {
        let conjunction = LiveExpr::Conj(vec![state(1), state(2)]);
        let all = LiveExpr::All(Box::new(conjunction.clone()));
        let closed = TBPar::from_items(vec![all.clone()]).positive_closure();
        let expected = [
            all.clone(),
            LiveExpr::NextExpr(Box::new(all)),
            conjunction,
            state(2),
            state(1),
        ];
        assert_eq!(closed.len(), expected.len());
        for (index, expr) in expected.iter().enumerate() {
            assert_eq!(closed.expr_at(index), expr);
        }

        let even = LiveExpr::Even(Box::new(state(1)));
        let closed = TBPar::from_items(vec![even.clone()]).positive_closure();
        assert_eq!(closed.expr_at(0), &even);
        assert_eq!(closed.expr_at(1), &LiveExpr::NextExpr(Box::new(even)));
        assert_eq!(closed.expr_at(2), &state(1));
    }

    #[test]
    fn triples_keep_the_order_of_the_particle() {
        let conj = LiveExpr::Conj(vec![state(1), state(2)]);
        let all = LiveExpr::All(Box::new(state(3)));
        let disj = LiveExpr::Disj(vec![state(4), state(5)]);
        let even = LiveExpr::Even(Box::new(state(6)));
        let set = TBPar::from_items(vec![conj.clone(), all.clone(), disj.clone(), even.clone()]);
        let alpha = set.alpha_triples();
        let beta = set.beta_triples();
        assert_eq!(alpha.len(), 2);
        assert_eq!(alpha[0].a(), &conj);
        assert_eq!(alpha[1].a(), &all);
        assert!(matches!(alpha[1].c(), LiveExpr::NextExpr(_)));
        assert_eq!(beta.len(), 2);
        assert_eq!(beta[0].a(), &disj);
        assert_eq!(beta[1].a(), &even);
        assert!(matches!(beta[1].c(), LiveExpr::NextExpr(_)));
    }

    #[test]
    fn local_consistency_rejects_a_formula_and_its_negation() {
        let clash = TBPar::from_items(vec![state(1), LiveExpr::Neg(Box::new(state(1)))]);
        assert!(!clash.is_locally_consistent());
        assert!(TBPar::from_items(vec![state(1), state(2)]).is_locally_consistent());
    }

    #[test]
    fn particle_vectors_use_order_insensitive_membership() {
        let first = TBPar::from_items(vec![state(1)]);
        let second = TBPar::from_items(vec![state(2), state(3)]);
        let left = TBParVec::from_items(vec![first.clone()]);
        let right = TBParVec::from_items(vec![second.clone()]);
        assert!(left.contains(&first));
        assert!(!left.contains(&second));
        let union = left.union(&right);
        assert_eq!(union.len(), 2);
        assert!(union.par_at(0).equals(&first));
        assert!(union.par_at(1).equals(&second));
    }

    #[test]
    fn fulfilling_a_promise_matches_the_java_condition() {
        let promise = LiveExpr::Even(Box::new(state(1)));
        let set = TBPar::from_items(vec![promise.clone()]);
        assert!(!set.is_fulfilling(&promise));
        assert!(set.append(state(1)).is_fulfilling(&promise));
        assert!(TBPar::new().is_fulfilling(&promise));
    }
}
