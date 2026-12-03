//! Fecho recursivo de partículas, com expansões alfa e beta na ordem do Java.

use crate::liveness::LiveExpr;

use super::{TBPar, TBParVec};

impl TBPar {
    /// `particleClosure`: fecha positivamente a fórmula inicial antes das expansões.
    pub fn particle_closure(&self) -> TBParVec {
        let positive = self.positive_closure();
        let alphas = positive.alpha_triples();
        let betas = positive.beta_triples();
        self.close_particle(alphas.as_slice(), betas.as_slice())
    }

    fn close_particle(&self, alphas: &[super::TBTriple], betas: &[super::TBTriple]) -> TBParVec {
        if !self.is_locally_consistent() {
            return TBParVec::new();
        }
        let mut terms = self.clone();
        let mut index = 0;
        while index < terms.len() {
            let expr = terms.expr_at(index).clone();
            let expansion = match &expr {
                LiveExpr::All(body) => Some((
                    body.as_ref().clone(),
                    LiveExpr::NextExpr(Box::new(expr.clone())),
                )),
                LiveExpr::Conj(items) => Some((items[0].clone(), items[1].clone())),
                _ => None,
            };
            if let Some((first, second)) = expansion {
                if terms.member(&first) {
                    if !terms.member(&second) {
                        terms = terms.append(second);
                    }
                } else if terms.member(&second) {
                    terms = terms.append(first);
                } else {
                    terms = terms.append2(first, second);
                }
            }
            index += 1;
        }
        loop {
            let mut done = true;
            for triple in alphas {
                if terms.member(triple.b()) && terms.member(triple.c()) && !terms.member(triple.a())
                {
                    terms = terms.append(triple.a().clone());
                    done = false;
                }
            }
            if done {
                break;
            }
        }
        if terms.len() > self.len() && !terms.is_locally_consistent() {
            return TBParVec::new();
        }
        terms.close_beta(alphas, betas)
    }

    fn close_beta(&self, alphas: &[super::TBTriple], betas: &[super::TBTriple]) -> TBParVec {
        for index in 0..self.len() {
            let expr = self.expr_at(index).clone();
            let expansion = match &expr {
                LiveExpr::Even(body) => Some((
                    body.as_ref().clone(),
                    LiveExpr::NextExpr(Box::new(expr.clone())),
                )),
                LiveExpr::Disj(items) => Some((items[0].clone(), items[1].clone())),
                _ => None,
            };
            if let Some((first, second)) = expansion {
                if !self.member(&first) && !self.member(&second) {
                    let left = self.append(first).close_particle(alphas, betas);
                    let right = self.append(second).close_particle(alphas, betas);
                    return left.union(&right);
                }
            }
        }
        for triple in betas {
            if (self.member(triple.b()) || self.member(triple.c())) && !self.member(triple.a()) {
                return self
                    .append(triple.a().clone())
                    .close_particle(alphas, betas);
            }
        }
        TBParVec::from_items(vec![self.clone()])
    }

    /// `impliedSuccessors`: desfaz um `NextExpr`; a folha semântica vira predicado de estado.
    pub fn implied_successors(&self) -> TBPar {
        let mut result = TBPar::new();
        for expr in &self.items {
            match expr {
                LiveExpr::NextExpr(body) => result.items.push(body.as_ref().clone()),
                LiveExpr::Next(node, context) => {
                    result
                        .items
                        .push(LiveExpr::State(*node, context.clone(), 0, None));
                }
                _ => {}
            }
        }
        result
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

    #[test]
    fn conjunction_needs_only_one_alpha_particle() {
        let conjunction = LiveExpr::Conj(vec![state(1), state(2)]);
        let result = TBPar::from_items(vec![conjunction.clone()]).particle_closure();
        assert_eq!(result.len(), 1);
        let particle = result.par_at(0);
        assert!(particle.member(&conjunction));
        assert!(particle.member(&state(1)) && particle.member(&state(2)));
    }

    #[test]
    fn disjunction_produces_two_beta_particles_in_order() {
        let disjunction = LiveExpr::Disj(vec![state(1), state(2)]);
        let result = TBPar::from_items(vec![disjunction]).particle_closure();
        assert_eq!(result.len(), 2);
        assert!(result.par_at(0).member(&state(1)));
        assert!(result.par_at(1).member(&state(2)));
    }

    #[test]
    fn eventually_has_the_promise_and_its_next_particle() {
        let even = LiveExpr::Even(Box::new(state(1)));
        let result = TBPar::from_items(vec![even.clone()]).particle_closure();
        assert_eq!(result.len(), 2);
        assert!(result.par_at(0).member(&state(1)));
        assert!(result.par_at(0).member(&even));
        assert!(result.par_at(1).member(&LiveExpr::NextExpr(Box::new(even))));
    }

    #[test]
    fn always_expands_to_body_and_next_formula() {
        let all = LiveExpr::All(Box::new(state(1)));
        let result = TBPar::from_items(vec![all.clone()]).particle_closure();
        assert_eq!(result.len(), 1);
        assert!(result.par_at(0).member(&state(1)));
        assert!(result.par_at(0).member(&LiveExpr::NextExpr(Box::new(all))));
    }

    #[test]
    fn contradictory_particles_are_discarded() {
        let contradiction = TBPar::from_items(vec![state(1), LiveExpr::Neg(Box::new(state(1)))]);
        assert_eq!(contradiction.particle_closure().len(), 0);
    }

    #[test]
    fn implied_successors_unwrap_both_next_representations() {
        let context = Context::empty();
        let set = TBPar::from_items(vec![
            LiveExpr::NextExpr(Box::new(state(1))),
            LiveExpr::Next(Nid(2), context.clone()),
            state(3),
        ]);
        let successors = set.implied_successors();
        assert_eq!(successors.len(), 2);
        assert_eq!(successors.expr_at(0), &state(1));
        assert_eq!(
            successors.expr_at(1),
            &LiveExpr::State(Nid(2), context, 0, None)
        );
    }
}
