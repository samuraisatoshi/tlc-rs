//! Os comandos da régua de valores sobre os conjuntos preguiçosos: os construtores (`cup`, `cap`, `diff`, `union`, `subset`, `sofcns`, `sofrcds`, `softuples`) e as operações `empty` e `subseteq`.
//!
//! Derivado de `xtask/oracle-tools/ValueDump.java (formato e comandos)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use tla_value::Value;

use super::{unescape, Failure, Outcome, Session};

/// Executa um comando de conjunto preguiçoso; `None` se o comando não é um deles.
pub(super) fn run(session: &mut Session, t: &[&str]) -> Option<Outcome> {
    let value = match t[0] {
        "cup" => Value::cup(session.v(t[1]), session.v(t[2])),
        "cap" => Value::cap(session.v(t[1]), session.v(t[2])),
        "diff" => Value::diff(session.v(t[1]), session.v(t[2])),
        "unionv" => Value::Union(std::sync::Arc::new(tla_value::lazy::SetUnion::new(
            session.v(t[1]),
        ))),
        "union" => match Value::union_of(session.v(t[1])) {
            Ok(value) => value,
            Err(error) => return Some(Err(error.into())),
        },
        "subset" => Value::subset(session.v(t[1])),
        "sofcns" => Value::set_of_fcns(session.v(t[1]), session.v(t[2])),
        "sofrcds" | "sofrcdsn" => {
            let n = (t.len() - 1) / 2;
            let mut names = Vec::with_capacity(n);
            let mut vals = Vec::with_capacity(n);
            for i in 0..n {
                names.push(tla_intern::intern(&unescape(t[1 + 2 * i])));
                vals.push(session.v(t[2 + 2 * i]));
            }
            match Value::set_of_rcds(names, vals, t[0] == "sofrcdsn") {
                Ok(value) => value,
                Err(error) => return Some(Err(error.into())),
            }
        }
        "softuples" => Value::set_of_tuples(session.values(&t[1..])),
        "rcup" | "rcap" | "rdiff" => return Some(reduce(session, t)),
        "empty" => {
            return Some(
                session
                    .recv(t[1])
                    .is_empty()
                    .map(|empty| Some(empty.to_string()))
                    .map_err(Failure::from),
            )
        }
        "subseteq" => {
            let this = session.recv(t[1]);
            return Some(match this.is_subset_eq(&session.v(t[2])) {
                Ok(Some(subset)) => Ok(Some(if subset { "TRUE" } else { "FALSE" }.to_string())),
                Ok(None) => Err(Failure::class_cast()),
                Err(error) => Err(error.into()),
            });
        }
        _ => return None,
    };
    session.values.push(value);
    Some(Ok(None))
}

/// `((Reducible) v).cup(w)` e parentes: o resultado é um valor novo (nulo se a conta falha, e
/// então o número dele fica ocupado). Um receptor que não é conjunto enumerado nem intervalo
/// dá `ClassCastException`.
fn reduce(session: &mut Session, t: &[&str]) -> Outcome {
    let this = session.v(t[1]);
    if matches!(this, Value::Null) {
        // `(Reducible) null` passa; é a chamada do método que lança
        panic!("NullPointerException: receptor nulo");
    }
    if !this.is_reducible() {
        return Err(Failure::class_cast());
    }
    let other = session.v(t[2]);
    let result = match t[0] {
        "rcup" => this.reducible_cup(&other),
        "rcap" => this.reducible_cap(&other),
        _ => this.reducible_diff(&other),
    }?;
    session.define(Some(result))
}
