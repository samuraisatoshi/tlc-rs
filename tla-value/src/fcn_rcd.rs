//! A função definida por enumeração `(d1 :> v1 @@ d2 :> v2)`: domínio e valores, ou um intervalo e valores; normalizada pela ordem dos elementos do domínio.
//!
//! Derivado de `tlc2/value/impl/FcnRcdValue.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::error::{fail, VResult};
use crate::interval::Interval;
use crate::shared::SharedList;
use crate::spin::{lock, Spin};
use crate::value::Value;

/// `FcnRcdValue`. Com `intv`, o domínio é o intervalo e `domain` é nulo; senão `domain` guarda os
/// elementos. O domínio é compartilhado entre cópias (`takeExcept`, `deepCopy`) e se ordena no
/// lugar, como no original. Normalizado, ele vira só de leitura (CD-TLARS-104).
#[derive(Debug)]
pub struct FcnRcd {
    domain: Option<Arc<SharedList<Value>>>,
    pub intv: Option<Interval>,
    pub values: Spin<Vec<Value>>,
    norm: AtomicBool,
}

impl FcnRcd {
    /// `new FcnRcdValue(domain, values, isNorm)`.
    pub fn from_domain(domain: Vec<Value>, values: Vec<Value>, is_norm: bool) -> FcnRcd {
        let domain = if is_norm {
            SharedList::sealed(domain)
        } else {
            SharedList::open(domain)
        };
        FcnRcd::with_shared_domain(Arc::new(domain), values, is_norm)
    }

    /// O mesmo domínio, compartilhado, com outros valores.
    pub fn with_shared_domain(
        domain: Arc<SharedList<Value>>,
        values: Vec<Value>,
        is_norm: bool,
    ) -> FcnRcd {
        FcnRcd {
            domain: Some(domain),
            intv: None,
            values: Spin::new(values),
            norm: AtomicBool::new(is_norm),
        }
    }

    /// `new FcnRcdValue(intv, values)`: um domínio que é um intervalo (sempre normalizado).
    pub fn from_interval(intv: Interval, values: Vec<Value>) -> FcnRcd {
        FcnRcd {
            domain: None,
            intv: Some(intv),
            values: Spin::new(values),
            norm: AtomicBool::new(true),
        }
    }

    /// `new FcnRcdValue(fcn, values)`: a mesma forma de domínio e a mesma marca, outros valores.
    pub fn with_values(&self, values: Vec<Value>) -> FcnRcd {
        FcnRcd {
            domain: self.domain.clone(),
            intv: self.intv,
            values: Spin::new(values),
            norm: AtomicBool::new(self.norm.load(Ordering::Relaxed)),
        }
    }

    pub fn is_normalized(&self) -> bool {
        self.norm.load(Ordering::Acquire)
    }

    /// Os valores, com a leitura que o estado da função permite: sem trava quando ela está
    /// normalizada (design D3), com a trava quando ainda pode mudar.
    #[inline]
    fn read_values<R>(&self, read: impl FnOnce(&[Value]) -> R) -> R {
        if self.is_normalized() {
            // SAFETY: normalizada, `normalize` já publicou a marca com `Release` e ninguém mais
            // escreve nos valores; ver `Spin::peek_unlocked`.
            let values = unsafe { self.values.peek_unlocked() };
            read(values)
        } else {
            read(&lock(&self.values))
        }
    }

    pub fn raw_len(&self) -> usize {
        self.read_values(|values| values.len())
    }

    pub fn value_at(&self, index: usize) -> Value {
        self.read_values(|values| values[index].clone())
    }

    /// O valor da posição `index`, lido no lugar: quem só lê não paga a cópia.
    pub fn with_value<R>(
        &self,
        index: usize,
        read: impl FnOnce(&Value) -> VResult<R>,
    ) -> VResult<R> {
        self.read_values(|values| read(&values[index]))
    }

    /// O domínio é uma lista (`domain != null`), e não um intervalo.
    pub fn has_domain_list(&self) -> bool {
        self.domain.is_some()
    }

    /// O elemento `index` do domínio em forma de lista (`domain[i]`): com o domínio em intervalo
    /// o array é nulo no original, e usá-lo é `NullPointerException`.
    pub fn domain_at(&self, index: usize) -> Value {
        match &self.domain {
            Some(domain) => domain.item(index),
            None => crate::value::npe(),
        }
    }

    /// O elemento `index` do domínio, lido no lugar; sem domínio em lista é `npe`.
    pub fn with_domain<R>(
        &self,
        index: usize,
        read: impl FnOnce(&Value) -> VResult<R>,
    ) -> VResult<R> {
        match &self.domain {
            Some(domain) => domain.with_at(index, read),
            None => crate::value::npe(),
        }
    }

    /// Roda `test` sobre `domain[index]`. Um domínio selado se empresta: sem cópia e sem trava.
    /// Um domínio aberto se copia antes, e a trava fica livre enquanto `test` roda.
    pub fn with_domain_unlocked<R>(
        &self,
        index: usize,
        test: impl FnOnce(&Value) -> VResult<R>,
    ) -> VResult<R> {
        match &self.domain {
            Some(domain) => match domain.frozen() {
                Some(items) => test(&items[index]),
                None => test(&domain.item(index)),
            },
            None => crate::value::npe(),
        }
    }

    pub fn domain_len(&self) -> usize {
        self.domain.as_ref().map_or(0, |domain| domain.len())
    }

    /// Uma cópia dos elementos do domínio em lista.
    pub fn domain_vec(&self) -> Vec<Value> {
        self.domain_list().to_vec()
    }

    /// O domínio para um `takeExcept`: compartilhado se a função está normalizada, senão uma cópia.
    pub fn domain_for_copy(&self) -> Arc<SharedList<Value>> {
        if self.is_normalized() {
            self.share_domain()
        } else {
            Arc::new(SharedList::open(self.domain_vec()))
        }
    }

    /// O mesmo domínio, compartilhado (`permute`).
    pub fn share_domain(&self) -> Arc<SharedList<Value>> {
        Arc::clone(self.domain_list())
    }

    fn domain_list(&self) -> &Arc<SharedList<Value>> {
        self.domain
            .as_ref()
            .expect("função sem intervalo tem domínio")
    }

    /// A trava da lista aberta do domínio; os testes a seguram para provar que uma leitura selada não a toma.
    #[cfg(test)]
    pub(crate) fn hold_domain_for_test(&self) -> impl Sized + '_ {
        self.domain_list().hold_live()
    }

    /// A trava dos valores; os testes a seguram para provar que a leitura de um objeto normalizado não a toma (CD-TLARS-108).
    #[cfg(test)]
    pub(crate) fn hold_values_for_test(&self) -> impl Sized + '_ {
        lock(&self.values)
    }

    /// `normalize()`: ordena o domínio (e os valores junto); erro se um elemento repete.
    /// Um domínio aberto é compartilhado por quem o copiou (`deepCopy`): quem o ordena segura a
    /// trava dele do começo ao fim, e outra thread que normaliza uma cópia espera e depois vê o
    /// domínio já ordenado, como se as duas normalizações rodassem uma depois da outra
    /// (CD-TLARS-108, ST-0077). A marca de normalizado sai com `Release`.
    pub fn normalize(&self) -> VResult<()> {
        if self.norm.load(Ordering::Acquire) {
            return Ok(());
        }
        let domain = self.domain_list();
        // um domínio selado já está ordenado e sem repetição: os laços não mudariam nada
        if !domain.is_sealed() {
            if let Some(sorted) = domain.edit(|items| self.sort_in_place(items)) {
                sorted?;
            }
            domain.seal();
        }
        self.norm.store(true, Ordering::Release);
        Ok(())
    }

    /// Os dois laços do original, sobre o domínio que esta thread tem na mão.
    fn sort_in_place(&self, items: &mut [Value]) -> VResult<()> {
        let dlen = items.len();
        for i in 1..dlen {
            let cmp = items[0].compare_to(&items[i])?;
            if cmp == 0 {
                return fail(format!(
                    "The value\n{}\noccurs multiple times in the function domain.",
                    items[i].to_text()
                ));
            } else if cmp > 0 {
                items.swap(0, i);
                lock(&self.values).swap(0, i);
            }
        }
        for i in 2..dlen {
            let d = items[i].clone();
            let v = lock(&self.values)[i].clone();
            let mut j = i;
            let mut cmp;
            loop {
                cmp = d.compare_to(&items[j - 1])?;
                if cmp >= 0 {
                    break;
                }
                items[j] = items[j - 1].clone();
                let moved = lock(&self.values)[j - 1].clone();
                lock(&self.values)[j] = moved;
                j -= 1;
            }
            if cmp == 0 {
                return fail(format!(
                    "The value\n{}\noccurs multiple times in the function domain.",
                    items[i].to_text()
                ));
            }
            items[j] = d;
            lock(&self.values)[j] = v;
        }
        Ok(())
    }
}
