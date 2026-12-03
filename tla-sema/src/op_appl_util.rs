//! Consultas ao `OpApplNode` que o gerador usa: a contagem de símbolos limitados e os
//! operandos como lista.
//!
//! Derivado de `tla2sany/semantic/OpApplNode.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

use crate::graph::*;
use crate::sema::Sema;

impl Sema {
    /// `getNumberOfBoundedBoundSymbols()`: uma tupla conta como um símbolo só.
    pub fn number_of_bounded_bound_symbols(&self, id: Nid) -> usize {
        let appl = self.op_appl(id);
        let Some(symbols) = &appl.bounded_bound_symbols else {
            return 0;
        };
        let tuples = appl
            .tuple_ors
            .as_ref()
            .expect("NullPointerException: tupleOrs nulo com símbolos limitados");
        symbols
            .iter()
            .enumerate()
            .map(|(i, group)| if tuples[i] { 1 } else { group.len() })
            .sum()
    }

    /// `getOperator().getName()` de um `OpApplNode`.
    pub fn operator_name(&self, id: Nid) -> crate::graph::Us {
        self.name(self.op_appl(id).operator)
    }
}
