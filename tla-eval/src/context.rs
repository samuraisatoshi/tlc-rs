//! O contexto de avaliação: uma lista persistente de pares (símbolo, valor), consultada pela identidade do símbolo.
//!
//! Derivado de `tlc2/util/Context.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::sync::Arc;

use tla_sema::graph::Nid;

use crate::obj::Obj;

#[derive(Debug)]
struct Link {
    /// `null` marca o começo de um ramo (`Context.branch`).
    name: Option<Nid>,
    value: Option<Obj>,
    next: Context,
    /// Um filtro de 64 bits com um bit por símbolo ligado nesta cadeia (o deste elo e os dos
    /// seguintes). Um símbolo cujo bit não está aceso não está na cadeia, e a consulta responde
    /// sem percorrê-la: a maioria das consultas é de operadores e variáveis globais, que nunca
    /// estão no contexto.
    mask: u64,
}

/// O bit do símbolo no filtro do contexto.
#[inline]
fn bit(name: Nid) -> u64 {
    1u64 << (name.0.wrapping_mul(0x9E37_79B1) >> 26)
}

/// `Context`. O contexto vazio é `Context::empty()`.
#[derive(Debug, Clone, Default)]
pub struct Context(Option<Arc<Link>>);

impl Context {
    /// `Context.Empty`.
    pub fn empty() -> Context {
        Context(None)
    }

    /// Uma cópia da cadeia de contexto com elos e valores `Arc` independentes para uma thread de
    /// busca.
    pub fn unshared_copy(&self) -> Context {
        Context(self.0.as_ref().map(|link| {
            Arc::new(Link {
                name: link.name,
                value: link.value.as_ref().map(Obj::unshared_copy),
                next: link.next.unshared_copy(),
                mask: link.mask,
            })
        }))
    }

    /// `Context.branch(base)`: um marcador de ramo sobre `base`; `lookup` com corte para nele.
    pub fn branch(base: &Context) -> Context {
        Context(Some(Arc::new(Link {
            name: None,
            value: None,
            next: base.clone(),
            mask: base.mask(),
        })))
    }

    /// `cons(name, value)`.
    pub fn cons(&self, name: Nid, value: Obj) -> Context {
        Context(Some(Arc::new(Link {
            name: Some(name),
            value: Some(value),
            next: self.clone(),
            mask: self.mask() | bit(name),
        })))
    }

    /// O filtro da cadeia inteira; o contexto vazio não liga símbolo algum.
    #[inline]
    fn mask(&self) -> u64 {
        match &self.0 {
            Some(link) => link.mask,
            None => 0,
        }
    }

    /// Se algum elo da cadeia pode ligar o símbolo: o bit dele no filtro. Um bit apagado prova que
    /// não há ligação em elo nenhum (o filtro é monotônico), então o `cutoff` não muda a resposta.
    #[inline]
    pub fn may_bind(&self, var: Nid) -> bool {
        self.mask() & bit(var) != 0
    }

    /// `lookup(var)` por empréstimo: quem só inspeciona o objeto não paga a contagem de referência.
    #[inline]
    pub fn lookup_ref(&self, var: Nid) -> Option<&Obj> {
        if self.mask() & bit(var) == 0 {
            return None;
        }
        let mut cur = self;
        while let Some(link) = &cur.0 {
            if link.name == Some(var) {
                return link.value.as_ref();
            }
            cur = &link.next;
        }
        None
    }

    /// `lookup(var)`: o valor mais recente do símbolo, se há.
    #[inline]
    pub fn lookup(&self, var: Nid) -> Option<Obj> {
        self.lookup_ref(var).cloned()
    }

    /// `lookup(var, cutoff)` por empréstimo.
    #[inline]
    pub fn lookup_cutoff_ref(&self, var: Nid, cutoff: bool) -> Option<&Obj> {
        if self.mask() & bit(var) == 0 {
            return None;
        }
        let mut cur = self;
        while let Some(link) = &cur.0 {
            match link.name {
                Some(name) => {
                    if name == var {
                        return link.value.as_ref();
                    }
                }
                None => {
                    if cutoff {
                        return None;
                    }
                }
            }
            cur = &link.next;
        }
        None
    }

    /// `lookup(var, cutoff)`: com `cutoff`, a busca para no marcador de ramo.
    #[inline]
    pub fn lookup_cutoff(&self, var: Nid, cutoff: bool) -> Option<Obj> {
        self.lookup_cutoff_ref(var, cutoff).cloned()
    }

    #[inline]
    pub fn same_chain(&self, other: &Context) -> bool {
        match (&self.0, &other.0) {
            (None, None) => true,
            (Some(left), Some(right)) => Arc::ptr_eq(left, right),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tla_value::Value;

    fn int(context: &Context, name: u32) -> Option<i32> {
        match context.lookup(Nid(name)) {
            Some(Obj::Value(Value::Int(value))) => Some(value),
            _ => None,
        }
    }

    fn bound(name: u32, value: i32) -> (Nid, Obj) {
        (Nid(name), Obj::Value(Value::Int(value)))
    }

    #[test]
    fn a_symbol_that_was_never_bound_is_not_found_and_the_last_binding_wins() {
        let mut context = Context::empty();
        assert_eq!(int(&context, 1), None);
        for (name, value) in [bound(1, 10), bound(2, 20), bound(1, 11)] {
            context = context.cons(name, value);
        }
        assert_eq!(int(&context, 1), Some(11));
        assert_eq!(int(&context, 2), Some(20));
        assert_eq!(int(&context, 3), None);
    }

    #[test]
    fn symbols_that_share_a_filter_bit_are_still_told_apart() {
        // Há mais símbolos do que bits: com 200 ligados todos continuam achando o seu valor e o
        // que não está ligado continua ausente, mesmo quando o bit dele está aceso por outro.
        let mut context = Context::empty();
        for name in 0..200u32 {
            let (key, value) = bound(name, name as i32 * 3);
            context = context.cons(key, value);
        }
        for name in 0..200u32 {
            assert_eq!(int(&context, name), Some(name as i32 * 3));
        }
        for name in 200..400u32 {
            assert_eq!(int(&context, name), None);
        }
    }

    #[test]
    fn the_branch_marker_cuts_the_search_only_when_asked_and_keeps_the_filter_of_its_base() {
        let base = Context::empty().cons(Nid(5), Obj::Value(Value::Int(50)));
        let branch = Context::branch(&base);
        let above = branch.cons(Nid(6), Obj::Value(Value::Int(60)));
        assert!(matches!(
            above.lookup_cutoff(Nid(5), false),
            Some(Obj::Value(Value::Int(50)))
        ));
        assert!(above.lookup_cutoff(Nid(5), true).is_none());
        assert!(matches!(
            above.lookup_cutoff(Nid(6), true),
            Some(Obj::Value(Value::Int(60)))
        ));
        assert!(above.lookup_cutoff(Nid(7), false).is_none());
    }
}
