//! A permutação de valores de modelo (usada pela simetria) e o grupo que as permutações dadas geram.
//!
//! Derivado de `tlc2/value/impl/MVPerm.java e MVPerms.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use crate::error::{fail, VResult};
use crate::model::{self, ModelValue};
use crate::value::Value;

/// `MVPerm`: para cada valor de modelo (pelo índice de criação), o valor para o qual ele vai, ou
/// nenhum se fica no lugar.
#[derive(Debug, Clone)]
pub struct MVPerm {
    elems: Vec<Option<ModelValue>>,
    inv: Vec<u16>,
    count: usize,
    bijective: bool,
}

impl MVPerm {
    pub fn new() -> MVPerm {
        let len = model::values_by_index().len();
        MVPerm {
            elems: vec![None; len],
            inv: (0..len as u16).collect(),
            count: 0,
            bijective: true,
        }
    }

    pub fn is_bijection(&self) -> bool {
        self.bijective
    }

    #[inline]
    pub fn is_identity(&self) -> bool {
        self.count == 0
    }

    #[inline]
    pub fn inv_index(&self, dst_index: usize) -> usize {
        usize::from(self.inv[dst_index])
    }

    #[inline]
    pub fn stabilizes_range(&self, base: usize, len: usize) -> bool {
        if !self.bijective || base + len > self.inv.len() {
            return false;
        }
        let lo = base as u16;
        let hi = (base + len) as u16;
        for &src in &self.inv[base..base + len] {
            if src < lo || src >= hi {
                return false;
            }
        }
        true
    }

    #[inline]
    pub fn map_model(&self, key: ModelValue) -> ModelValue {
        self.elems
            .get(key.index as usize)
            .and_then(|slot| *slot)
            .unwrap_or(key)
    }

    fn refresh_bijective(&mut self) {
        let len = self.elems.len();
        if self.inv.len() != len {
            self.inv.resize(len, 0);
        }
        if len <= 64 {
            let mut seen = 0u64;
            for (idx, slot) in self.elems.iter().enumerate() {
                let dst = slot.map_or(idx, |mv| mv.index as usize);
                if dst >= len {
                    self.bijective = false;
                    return;
                }
                let bit = 1u64 << dst;
                if (seen & bit) != 0 {
                    self.bijective = false;
                    return;
                }
                seen |= bit;
                self.inv[dst] = idx as u16;
            }
            self.bijective = true;
            return;
        }
        let mut seen = vec![false; len];
        for (idx, slot) in self.elems.iter().enumerate() {
            let dst = slot.map_or(idx, |mv| mv.index as usize);
            if dst >= len || seen[dst] {
                self.bijective = false;
                return;
            }
            seen[dst] = true;
            self.inv[dst] = idx as u16;
        }
        self.bijective = true;
    }

    /// `size()`: quantos valores se movem.
    pub fn size(&self) -> usize {
        self.count
    }

    /// `get(k)`: para onde `k` vai, se vai.
    pub fn get(&self, key: &ModelValue) -> Option<ModelValue> {
        self.elems[key.index as usize]
    }

    /// `put(m1, m2)`: só registra se são diferentes e `m1` ainda não vai a lugar nenhum. A
    /// comparação é o `equals` dos valores de modelo, que recusa valores de tipos diferentes.
    pub fn put(&mut self, key: &ModelValue, value: &ModelValue) -> VResult<()> {
        let same = Value::Model(*key).equals(&Value::Model(*value))?;
        if !same && self.elems[key.index as usize].is_none() {
            self.elems[key.index as usize] = Some(*value);
            self.count += 1;
            self.refresh_bijective();
        }
        Ok(())
    }

    fn put_at(&mut self, index: usize, value: Option<ModelValue>) {
        if self.elems[index].is_none() {
            if let Some(value) = value {
                self.elems[index] = Some(value);
                self.count += 1;
                self.refresh_bijective();
            }
        }
    }

    /// `compose(perm)`.
    pub fn compose(&self, other: &MVPerm) -> MVPerm {
        let mvs = model::values_by_index();
        let mut result = MVPerm::new();
        for (i, slot) in self.elems.iter().enumerate() {
            match slot {
                None => result.put_at(i, other.elems[i]),
                Some(target) => match other.elems[target.index as usize] {
                    None => result.put_at(i, Some(*target)),
                    Some(next) => {
                        if mvs[i].val != next.val {
                            result.put_at(i, Some(next));
                        }
                    }
                },
            }
        }
        result
    }

    /// `getAllModelValues()`.
    pub fn all_model_values(&self) -> Vec<ModelValue> {
        self.elems.iter().flatten().copied().collect()
    }
}

impl Default for MVPerm {
    fn default() -> Self {
        MVPerm::new()
    }
}

impl PartialEq for MVPerm {
    fn eq(&self, other: &MVPerm) -> bool {
        self.elems.len() == other.elems.len()
            && self
                .elems
                .iter()
                .zip(&other.elems)
                .all(|(a, b)| match (a, b) {
                    (None, None) => true,
                    (Some(a), Some(b)) => a.val == b.val,
                    _ => false,
                })
    }
}

/// `MVPerms.permutationSubgroup(enumerable)`: as permutações que as funções do conjunto dão e
/// todas as composições delas, na ordem em que aparecem.
pub fn permutation_subgroup(functions: &Value) -> VResult<Vec<MVPerm>> {
    let mut elements = functions
        .elements()?
        .expect("o conjunto de simetria é enumerável");
    let mut perms: Vec<MVPerm> = Vec::new();
    while let Some(elem) = elements.next_element()? {
        let Some(Value::Fcn(fcn)) = elem.to_fcn_rcd()? else {
            return fail("The symmetry operator must specify a set of functions.");
        };
        let mut perm = MVPerm::new();
        for i in 0..fcn.domain_len() {
            match (fcn.domain_at(i), fcn.value_at(i)) {
                (Value::Model(key), Value::Model(value)) => perm.put(&key, &value)?,
                _ => return fail("Symmetry function must have model values as domain and range."),
            }
        }
        if perm.size() > 0 && !perms.contains(&perm) {
            perms.push(perm);
        }
    }
    let generators = perms.len();
    let mut start = 0;
    loop {
        let end = perms.len();
        for i in 0..generators {
            for j in start..end {
                let composed = perms[i].compose(&perms[j]);
                if composed.size() > 0 && !perms.contains(&composed) {
                    perms.push(composed);
                }
            }
        }
        if end == perms.len() {
            break;
        }
        start = end;
    }
    Ok(perms)
}
