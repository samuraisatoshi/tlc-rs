//! O odômetro que enumera um produto de conjuntos: um enumerador por posição, e o da última posição gira mais rápido.
//!
//! Derivado de `tlc2/value/impl/{SetOfFcnsValue, SetOfRcdsValue, SetOfTuplesValue}.java (Enumerator)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use crate::enumerate::Elements;
use crate::error::VResult;
use crate::value::Value;

/// O estado `enums`, `currentElems` e `isDone` que os três enumeradores de produto compartilham.
#[derive(Debug)]
pub(super) struct Odometer {
    /// `null` quando alguma posição não tem elemento (o produto é vazio).
    enums: Option<Vec<Option<Elements>>>,
    current: Vec<Option<Value>>,
    done: bool,
}

impl Odometer {
    /// Um odômetro de `len` posições, ainda sem enumeradores.
    pub fn new(len: usize) -> Odometer {
        Odometer {
            enums: Some((0..len).map(|_| None).collect()),
            current: vec![None; len],
            done: false,
        }
    }

    pub fn empty() -> Odometer {
        Odometer {
            enums: None,
            current: Vec::new(),
            done: true,
        }
    }

    /// O trecho do construtor que liga o enumerador da posição `index` e lê o primeiro elemento.
    /// Devolve `false` se a posição não tem elemento: o produto é vazio e o laço do construtor
    /// para.
    pub fn attach(&mut self, index: usize, mut elements: Elements) -> VResult<bool> {
        let first = elements.next_element()?;
        let empty = first.is_none();
        self.current[index] = first;
        self.enums
            .as_mut()
            .expect("o odômetro ainda tem enumeradores")[index] = Some(elements);
        if empty {
            self.enums = None;
            self.done = true;
        }
        Ok(!empty)
    }

    pub fn is_done(&self) -> bool {
        self.done
    }

    pub fn set_done(&mut self) {
        self.done = true;
    }

    pub fn len(&self) -> usize {
        self.current.len()
    }

    /// `reset()`: volta cada posição ao primeiro elemento (sem enumeradores, não faz nada).
    pub fn reset(&mut self) -> VResult<()> {
        if let Some(enums) = &mut self.enums {
            for (i, slot) in enums.iter_mut().enumerate() {
                let elements = slot.as_mut().expect("enumerador ligado");
                elements.reset()?;
                self.current[i] = elements.next_element()?;
            }
            self.done = false;
        }
        Ok(())
    }

    /// O elemento atual de cada posição (um `null` de Java, se a posição ficou sem elemento) e o
    /// avanço do odômetro para o próximo: a última posição avança; se acabou, volta ao começo e
    /// a anterior avança; se a primeira acabou, o produto terminou.
    pub fn advance(&mut self) -> VResult<Vec<Value>> {
        let snapshot: Vec<Value> = self
            .current
            .iter()
            .map(|elem| elem.clone().unwrap_or(Value::Null))
            .collect();
        for i in (0..self.current.len()).rev() {
            let enums = self.enums.as_mut().expect("o odômetro tem enumeradores");
            let elements = enums[i].as_mut().expect("enumerador ligado");
            self.current[i] = elements.next_element()?;
            if self.current[i].is_some() {
                break;
            }
            if i == 0 {
                self.done = true;
                break;
            }
            elements.reset()?;
            self.current[i] = elements.next_element()?;
        }
        Ok(snapshot)
    }
}
