use super::bt_graph::{CheckBits, CheckMask};
use super::compact_graph::CompactBehaviorGraph;
use super::tb_graph::TBGraph;
use super::LiveExpr;

pub(crate) struct ActionMask {
    positive: CheckMask,
    negative: CheckMask,
}

impl ActionMask {
    pub(crate) fn compile(tableau: &TBGraph, check_action: &[LiveExpr]) -> Vec<Self> {
        let mut out = Vec::with_capacity(tableau.len());
        for index in 0..tableau.len() {
            let mut pos = Vec::new();
            let mut neg = Vec::new();
            for predicate in tableau.get_node(index).action_preds() {
                match predicate {
                    LiveExpr::Action(..) => {
                        pos.push(bin_index(check_action, predicate));
                    }
                    LiveExpr::Neg(body) => {
                        neg.push(bin_index(check_action, body));
                    }
                    _ => unreachable!(),
                }
            }
            out.push(Self {
                positive: CheckMask::from_indices(&pos),
                negative: CheckMask::from_indices(&neg),
            });
        }
        out
    }

    #[inline]
    pub(crate) fn matches(
        &self,
        behavior: &CompactBehaviorGraph,
        branch: usize,
        edge_idx: usize,
    ) -> bool {
        behavior.action_matches_mask(branch, edge_idx, &self.positive)
            && behavior.action_matches_none_mask(branch, edge_idx, &self.negative)
    }

    #[inline]
    pub(crate) fn matches_bits(&self, bits: &CheckBits) -> bool {
        self.positive.passes(bits) && self.negative.passes_none(bits)
    }
}

fn bin_index(check_action: &[LiveExpr], leaf: &LiveExpr) -> usize {
    check_action
        .iter()
        .position(|candidate| candidate == leaf)
        .expect("action predicate missing from solution action bin")
}
