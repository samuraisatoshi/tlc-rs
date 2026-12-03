//! O texto de um valor (`toString`) e o das cadeias com os caracteres especiais escapados.
//!
//! Derivado de `tlc2/value/impl/*Value.java (toString de cada tipo) e StringValue.java (PrintVersion)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use crate::enumerate::lazy_variants;
use crate::error::VResult;
use crate::value::{npe, Value};

impl Value {
    /// `toString(StringBuffer sb, int offset, boolean swallow)`: acrescenta o texto do valor a `out`.
    pub fn print(&self, out: &mut String, offset: i32, swallow: bool) -> VResult<()> {
        crate::source::guard(self, || self.print_unguarded(out, offset, swallow))
    }

    /// `print` sem o embrulho da exceção (`source::guard`).
    fn print_unguarded(&self, out: &mut String, offset: i32, swallow: bool) -> VResult<()> {
        match self {
            Value::Null => npe(),
            Value::Bool(value) => out.push_str(if *value { "TRUE" } else { "FALSE" }),
            Value::Int(value) => out.push_str(&value.to_string()),
            Value::Str(tok) => {
                out.push('"');
                out.push_str(&print_version(&tok_text(*tok)));
                out.push('"');
            }
            Value::Model(model) => out.push_str(&tok_text(model.val)),
            Value::Undef => out.push_str("UNDEF"),
            Value::Interval(interval) => out.push_str(&interval.text()),
            Value::Set(set) => {
                // toString normaliza o conjunto, e isso muda o objeto: como no original.
                if !set.is_normalized() {
                    set.normalize()?;
                }
                out.push('{');
                let len = set.raw_len();
                for i in 0..len {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    set.raw_at(i).print(out, offset, swallow)?;
                }
                out.push('}');
            }
            Value::Tuple(tuple) => {
                out.push_str("<<");
                for (i, elem) in tuple.elems.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    elem.print(out, offset, swallow)?;
                }
                out.push_str(">>");
            }
            Value::Record(record) => {
                out.push('[');
                for i in 0..record.len() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    out.push_str(&tok_text(record.name_at(i)));
                    out.push_str(" |-> ");
                    record.value_at(i).print(out, offset, swallow)?;
                }
                out.push(']');
            }
            Value::Fcn(_) => self.print_fcn(out, offset, swallow)?,
            lazy_variants!() => self
                .lazy()
                .expect("um conjunto preguiçoso")
                .print(self, out, offset, swallow)?,
            Value::Ext(ext) => ext.print(self, out, offset, swallow)?,
        }
        Ok(())
    }

    /// `FcnRcdValue.toString`: a função vazia, a forma de registro, a de tupla ou a geral.
    fn print_fcn(&self, out: &mut String, offset: i32, swallow: bool) -> VResult<()> {
        let Value::Fcn(fcn) = self else {
            unreachable!("print_fcn de uma função")
        };
        let len = fcn.raw_len();
        if len == 0 {
            out.push_str("<< >>");
        } else if is_rcd(fcn) {
            out.push('[');
            for i in 0..len {
                if i > 0 {
                    out.push_str(", ");
                }
                let Value::Str(tok) = fcn.domain_at(i) else {
                    unreachable!("domínio de cadeias")
                };
                out.push_str(&tok_text(tok));
                out.push_str(" |-> ");
                fcn.value_at(i).print(out, offset, swallow)?;
            }
            out.push(']');
        } else if is_tuple(fcn)? {
            out.push_str("<<");
            for i in 0..len {
                if i > 0 {
                    out.push_str(", ");
                }
                fcn.value_at(i).print(out, offset, swallow)?;
            }
            out.push_str(">>");
        } else {
            out.push('(');
            for i in 0..len {
                if i > 0 {
                    out.push_str(" @@ ");
                }
                fcn.domain_at(i).print(out, offset, swallow)?;
                out.push_str(" :> ");
                fcn.value_at(i).print(out, offset, swallow)?;
            }
            out.push(')');
        }
        Ok(())
    }
}

fn tok_text(tok: tla_intern::Tok) -> String {
    tla_intern::text_of(tok)
        .map(|t| t.to_string())
        .unwrap_or_default()
}

/// `StringValue.PrintVersion(str)`: escapa `"`, `\`, tabulação, quebra de linha, avanço de página
/// e retorno de carro.
pub fn print_version(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\u{000C}' => out.push_str("\\f"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
    out
}

/// `FcnRcdValue.isName(name)`: o nome parece um identificador de campo (letras, dígitos e `_`, com
/// ao menos uma letra, e não `WF_...` nem `SF_...`).
fn is_name(name: &str) -> bool {
    let units: Vec<u16> = name.encode_utf16().collect();
    let mut has_letter = false;
    for &unit in &units {
        if unit == u16::from(b'_') {
            continue;
        }
        let ch = char::from_u32(u32::from(unit));
        if !ch.is_some_and(char::is_alphanumeric) {
            return false;
        }
        has_letter = has_letter || ch.is_some_and(char::is_alphabetic);
    }
    has_letter && (units.len() < 4 || (!name.starts_with("WF_") && !name.starts_with("SF_")))
}

/// `FcnRcdValue.isRcd()`.
fn is_rcd(fcn: &crate::fcn_rcd::FcnRcd) -> bool {
    if fcn.intv.is_some() {
        return false;
    }
    (0..fcn.domain_len()).all(|i| match fcn.domain_at(i) {
        Value::Str(tok) => is_name(&tok_text(tok)),
        _ => false,
    })
}

/// `FcnRcdValue.isTuple()`: o domínio é `1..n` (a função normaliza no meio, como no original).
fn is_tuple(fcn: &crate::fcn_rcd::FcnRcd) -> VResult<bool> {
    if let Some(intv) = fcn.intv {
        return Ok(intv.low == 1);
    }
    for i in 0..fcn.domain_len() {
        if !matches!(fcn.domain_at(i), Value::Int(_)) {
            return Ok(false);
        }
    }
    fcn.normalize()?;
    for i in 0..fcn.domain_len() {
        if !matches!(fcn.domain_at(i), Value::Int(v) if v == i as i32 + 1) {
            return Ok(false);
        }
    }
    Ok(true)
}
