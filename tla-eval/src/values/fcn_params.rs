//! Os parâmetros de uma função `[x \in S, <<y, z>> \in T |-> e]`: os nomes, quais são tuplas e os conjuntos de onde vêm (`FcnParams`).
//!
//! Derivado de `tlc2/value/impl/FcnParams.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use tla_msg::ec;
use tla_sema::graph::Nid;
use tla_value::error::{fail, fail_code, VResult};
use tla_value::{Elements, ElementsSource, Value};

use crate::tool::ToolInner;

/// `FcnParams`.
#[derive(Debug, Clone)]
pub struct FcnParams {
    pub formals: Vec<Vec<Nid>>,
    pub is_tuples: Vec<bool>,
    pub domains: Vec<Value>,
    /// `argLen`: o número de argumentos (uma tupla conta um).
    pub arg_len: usize,
}

impl FcnParams {
    /// `new FcnParams(formals, isTuples, domains)`.
    pub fn new(formals: Vec<Vec<Nid>>, is_tuples: Vec<bool>, domains: Vec<Value>) -> FcnParams {
        let arg_len = formals
            .iter()
            .zip(&is_tuples)
            .map(|(names, is_tuple)| if *is_tuple { 1 } else { names.len() })
            .sum();
        FcnParams {
            formals,
            is_tuples,
            domains,
            arg_len,
        }
    }

    /// `length()`.
    pub fn length(&self) -> usize {
        self.arg_len
    }

    /// `size()`: o número de argumentos possíveis, ou o erro de estouro.
    pub fn size(&self, tool: &ToolInner) -> VResult<i32> {
        let mut sz: i64 = 1;
        for (i, domain) in self.domains.iter().enumerate() {
            let sz1 = i64::from(domain.size()?);
            if !self.is_tuples[i] {
                for _ in 1..self.formals[i].len() {
                    sz *= sz1;
                    if sz < i64::from(i32::MIN) || sz > i64::from(i32::MAX) {
                        return self.overflow(tool);
                    }
                }
            }
            sz *= sz1;
            if sz < i64::from(i32::MIN) || sz > i64::from(i32::MAX) {
                return self.overflow(tool);
            }
        }
        Ok(sz as i32)
    }

    fn overflow(&self, tool: &ToolInner) -> VResult<i32> {
        fail_code(
            ec::TLC_MODULE_OVERFLOW,
            format!("the number of elements in:\n{}", self.text(tool)?),
        )
    }

    /// `toString()`.
    pub fn text(&self, tool: &ToolInner) -> VResult<String> {
        let mut out = String::new();
        for (i, domain) in self.domains.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            let ids = &self.formals[i];
            if self.is_tuples[i] {
                out.push_str("<<");
                for (j, id) in ids.iter().enumerate() {
                    if j > 0 {
                        out.push_str(", ");
                    }
                    out.push_str(&tool.sema.name(*id));
                }
                out.push_str(">>");
            } else {
                out.push_str(&tool.sema.name(ids[0]));
            }
            out.push_str(&format!(" \\in {}", domain.text()?));
        }
        Ok(out)
    }

    /// `elements()`: os argumentos possíveis, como tuplas (ou os elementos do único domínio).
    pub fn elements(&self) -> VResult<Elements> {
        if self.arg_len == 1 {
            if !self.domains[0].is_enumerable() {
                return fail("The domains of formal parameters must be enumerable.");
            }
            return Ok(self.domains[0].elements()?.expect("enumerável"));
        }
        Ok(Elements::Lazy(Box::new(ParamsElements::new(self)?)))
    }
}

/// `FcnParams.Enumerator`: as tuplas de argumentos, com o primeiro argumento variando mais
/// depressa. Reproduz o índice do original, que usa `enums[i]` (o do domínio) no lugar de
/// `enums[idx]` (o do argumento) ao ler o primeiro elemento de uma tupla.
#[derive(Debug)]
struct ParamsElements {
    arg_len: usize,
    enums: Option<Vec<Option<Elements>>>,
    current: Option<Vec<Option<Value>>>,
}

impl ParamsElements {
    fn new(params: &FcnParams) -> VResult<ParamsElements> {
        let arg_len = params.arg_len;
        let mut enums: Vec<Option<Elements>> = (0..arg_len).map(|_| None).collect();
        let mut current: Vec<Option<Value>> = vec![None; arg_len];
        let mut idx = 0;
        for (i, domain) in params.domains.iter().enumerate() {
            if !domain.is_enumerable() {
                return fail("The domains of the parameters must be enumerable.");
            }
            if params.is_tuples[i] {
                enums[idx] = domain.elements()?;
                let Some(source) = enums.get_mut(i).and_then(Option::as_mut) else {
                    panic!("NullPointerException: enumerador nulo");
                };
                current[idx] = source.next_element()?;
                if current[idx].is_none() {
                    return Ok(ParamsElements {
                        arg_len,
                        enums: None,
                        current: None,
                    });
                }
                idx += 1;
            } else {
                let max_idx = idx + params.formals[i].len();
                while idx < max_idx {
                    enums[idx] = domain.elements()?;
                    current[idx] = enums[idx]
                        .as_mut()
                        .expect("acabou de criar")
                        .next_element()?;
                    if current[idx].is_none() {
                        return Ok(ParamsElements {
                            arg_len,
                            enums: None,
                            current: None,
                        });
                    }
                    idx += 1;
                }
            }
        }
        Ok(ParamsElements {
            arg_len,
            enums: Some(enums),
            current: Some(current),
        })
    }
}

impl ElementsSource for ParamsElements {
    fn reset(&mut self) -> VResult<()> {
        if let (Some(enums), Some(current)) = (&mut self.enums, &mut self.current) {
            for i in 0..enums.len() {
                let source = enums[i].as_mut().expect("enumerador ligado");
                source.reset()?;
                current[i] = source.next_element()?;
            }
        }
        Ok(())
    }

    fn next_element(&mut self) -> VResult<Option<Value>> {
        let (Some(enums), Some(current)) = (&mut self.enums, &mut self.current) else {
            return Ok(None);
        };
        let elems: Vec<Value> = current
            .iter()
            .map(|elem| elem.clone().unwrap_or(Value::Null))
            .collect();
        for i in 0..self.arg_len {
            let source = enums[i].as_mut().expect("enumerador ligado");
            current[i] = source.next_element()?;
            if current[i].is_some() {
                break;
            }
            if i == self.arg_len - 1 {
                self.enums = None;
                self.current = None;
                break;
            }
            source.reset()?;
            current[i] = source.next_element()?;
        }
        Ok(Some(Value::tuple(elems)))
    }
}
