//! Os conjuntos preguiçosos: união, interseção e diferença de dois conjuntos, união de um conjunto de conjuntos, partes de um conjunto, conjuntos de funções, de registros e de tuplas. Cada um guarda os conjuntos de que é feito e, depois de convertido, o conjunto enumerado equivalente.
//!
//! Derivado de `tlc2/value/impl/{SetCupValue, SetCapValue, SetDiffValue, UnionValue, SubsetValue, SetOfFcnsValue, SetOfRcdsValue, SetOfTuplesValue}.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

mod cache;
mod cap;
mod cup;
mod diff;
mod odometer;
mod set_of_fcns;
mod set_of_fcns_space;
mod set_of_rcds;
mod set_of_tuples;
mod subset;
#[cfg(test)]
mod tests;
mod union;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub use cache::LazyCache;
pub use cap::SetCap;
pub use cup::SetCup;
pub use diff::SetDiff;
pub use set_of_fcns::SetOfFcns;
pub(crate) use set_of_fcns_space::SpaceState as SetOfFcnsSpace;
pub use set_of_rcds::SetOfRcds;
pub use set_of_tuples::SetOfTuples;
pub use subset::SetSubset;
pub use union::SetUnion;

use crate::enumerate::Elements;
use crate::error::VResult;
use crate::set_enum::SetEnum;
use crate::value::Value;

/// `TLCGlobals.expand`: `-terse` desliga a enumeração dos conjuntos preguiçosos ao imprimir.
static EXPAND: AtomicBool = AtomicBool::new(true);
/// `TLCGlobals.enumBound`: o maior conjunto de funções, registros ou tuplas que se imprime enumerado.
const ENUM_BOUND: i64 = 2000;

/// `-terse` (`TLCGlobals.expand = false`): os conjuntos preguiçosos se imprimem como foram escritos.
pub fn set_expand(expand: bool) {
    EXPAND.store(expand, Ordering::Relaxed);
}

#[inline]
pub fn is_expand_enabled() -> bool {
    EXPAND.load(Ordering::Relaxed)
}

/// O valor de `TLCGlobals.expand` neste momento.
pub(crate) fn expand() -> bool {
    EXPAND.load(Ordering::Relaxed)
}

/// O que as classes de conjunto preguiçoso têm em comum: o conjunto convertido em cache e as
/// operações de um valor. Os métodos recebem o valor que embrulha o conjunto (`me`) porque as
/// mensagens de erro imprimem o conjunto (`Values.ppr(this.toString())`).
pub(crate) trait LazySet: std::fmt::Debug {
    fn cache(&self) -> &LazyCache;
    /// `getKind()`.
    fn kind(&self) -> u8;
    /// `elements()`: o enumerador próprio, ou o do conjunto convertido se há.
    fn elements(&self, me: &Value) -> VResult<Elements>;
    fn member(&self, me: &Value, elem: &Value) -> VResult<bool>;
    fn is_finite(&self, me: &Value) -> VResult<bool>;
    fn size(&self, me: &Value) -> VResult<i32>;
    fn is_normalized(&self) -> bool;
    fn normalize(&self) -> VResult<()>;
    fn deep_normalize(&self) -> VResult<()>;
    fn is_defined(&self) -> bool;
    /// `toString(sb, offset, swallow)`.
    fn print(&self, me: &Value, out: &mut String, offset: i32, swallow: bool) -> VResult<()>;
    /// O texto do erro de aplicar `EXCEPT` ao conjunto: `single` é a forma de um só `ValueExcept`.
    fn except_message(&self, me: &Value, single: bool) -> VResult<String>;

    /// A capacidade com que `toSetEnum()` cria o vetor de elementos (`new ValueVec(n)`); o
    /// padrão é o vetor sem capacidade inicial. Pode falhar: `SUBSET S` calcula o tamanho.
    fn vec_capacity(&self, _me: &Value) -> VResult<usize> {
        Ok(0)
    }

    /// A marca de normalizado do conjunto que `toSetEnum()` devolve, avaliada depois de enumerar.
    fn enumerated_is_normalized(&self) -> bool {
        false
    }

    /// `toSetEnum()`: o conjunto em cache, ou os elementos enumerados.
    fn to_set_enum(&self, me: &Value) -> VResult<Arc<SetEnum>> {
        if let Some(ready) = self.cache().ready() {
            return Ok(ready);
        }
        let capacity = self.vec_capacity(me)?;
        let mut elements = self.elements(me)?;
        let values = elements.collect_all(capacity)?;
        Ok(Arc::new(SetEnum::new(
            values,
            self.enumerated_is_normalized(),
        )))
    }

    /// `convertAndCache()`.
    fn convert_and_cache(&self, me: &Value) -> VResult<Arc<SetEnum>> {
        self.cache().convert_and_cache(|| self.to_set_enum(me))
    }

    /// `compareTo(obj)`: converte e compara o conjunto enumerado.
    fn compare_to(&self, me: &Value, other: &Value) -> VResult<i32> {
        Value::Set(self.convert_and_cache(me)?).compare_to(other)
    }

    /// `equals(obj)`.
    fn equals(&self, me: &Value, other: &Value) -> VResult<bool> {
        Value::Set(self.convert_and_cache(me)?).equals(other)
    }

    /// `fingerPrint(fp)`.
    fn fingerprint(&self, me: &Value, fp64: &crate::fp64::Fp64, fp: u64) -> VResult<u64> {
        Value::Set(self.convert_and_cache(me)?).fingerprint(fp64, fp)
    }
}

impl Value {
    /// O conjunto preguiçoso que este valor é, se é.
    pub(crate) fn lazy(&self) -> Option<&dyn LazySet> {
        match self {
            Value::Cup(set) => Some(&**set),
            Value::Cap(set) => Some(&**set),
            Value::Diff(set) => Some(&**set),
            Value::Union(set) => Some(&**set),
            Value::Subset(set) => Some(&**set),
            Value::SetOfFcns(set) => Some(&**set),
            Value::SetOfRcds(set) => Some(&**set),
            Value::SetOfTuples(set) => Some(&**set),
            Value::Bool(_)
            | Value::Int(_)
            | Value::Str(_)
            | Value::Model(_)
            | Value::Undef
            | Value::Set(_)
            | Value::Interval(_)
            | Value::Tuple(_)
            | Value::Record(_)
            | Value::Fcn(_)
            | Value::Ext(_)
            | Value::Null => None,
        }
    }

    /// `new SetCupValue(set1, set2)`.
    pub fn cup(set1: Value, set2: Value) -> Value {
        Value::Cup(Arc::new(SetCup::new(set1, set2)))
    }

    /// `new SetCapValue(set1, set2)`.
    pub fn cap(set1: Value, set2: Value) -> Value {
        Value::Cap(Arc::new(SetCap::new(set1, set2)))
    }

    /// `new SetDiffValue(set1, set2)`.
    pub fn diff(set1: Value, set2: Value) -> Value {
        Value::Diff(Arc::new(SetDiff::new(set1, set2)))
    }

    /// `new SubsetValue(set)`.
    pub fn subset(set: Value) -> Value {
        Value::Subset(Arc::new(SetSubset::new(set)))
    }

    /// `new SetOfFcnsValue(domain, range)`.
    pub fn set_of_fcns(domain: Value, range: Value) -> Value {
        Value::SetOfFcns(Arc::new(SetOfFcns::new(domain, range)))
    }

    /// `new SetOfRcdsValue(names, values, isNorm)`.
    pub fn set_of_rcds(
        names: Vec<tla_intern::Tok>,
        values: Vec<Value>,
        is_norm: bool,
    ) -> VResult<Value> {
        Ok(Value::SetOfRcds(Arc::new(SetOfRcds::new(
            names, values, is_norm,
        )?)))
    }

    /// `new SetOfTuplesValue(sets)`.
    pub fn set_of_tuples(sets: Vec<Value>) -> Value {
        Value::SetOfTuples(Arc::new(SetOfTuples::new(sets)))
    }

    /// `UnionValue.union(val)`: o conjunto enumerado da união quando `val` e todos os seus
    /// elementos são conjuntos enumerados; senão a união preguiçosa.
    pub fn union_of(val: Value) -> VResult<Value> {
        union::union(val)
    }

    #[inline]
    pub fn cached_set_enum(&self) -> Option<Arc<SetEnum>> {
        self.lazy()?.cache().ready()
    }
}

/// O texto de um valor para as mensagens: `Values.ppr(v.toString())`.
fn shown(value: &Value) -> VResult<String> {
    value.ppr()
}
