//! O primeiro erro da busca em paralelo e o relato dele pela thread principal: os métodos de
//! `errors.rs` são os mesmos do worker de um thread, então a mensagem e o traço não mudam.

use std::sync::Arc;

use tla_eval::action::Action;
use tla_eval::state::StateMut;
use tla_value::error::Thrown;

use crate::report;

use super::pool::Shared;
use super::thrown;
use super::{Checker, Entry};

/// O primeiro erro da busca em paralelo, com o que a thread principal precisa para o refazer.
pub(super) enum Fault {
    /// `doNextSetErr`: invariante, propriedade de ação ou deadlock violados.
    Violation {
        current: Entry,
        successor: Option<Arc<StateMut>>,
        code: i32,
        parameter: Option<String>,
    },
    /// `doNextSetErr`: o sucessor não atribui valor a todas as variáveis.
    Incomplete {
        current: Entry,
        successor: Arc<StateMut>,
        action: Action,
    },
    /// `doNextEvalFailed`: a avaliação de uma invariante ou de uma propriedade de ação falhou.
    EvalFailed {
        current: Entry,
        successor: Arc<StateMut>,
        code: i32,
        name: String,
        error: Thrown,
    },
    /// `doNextFailed` ou o aviso de exceção inesperada: a geração lançou uma exceção que nenhum
    /// tratamento da violação pegou.
    NextFailed {
        current: Entry,
        error: Thrown,
    },
    LiveEval(tla_value::ValueError),
    Limit,
}

/// O que o `Worker` de um thread só teria impresso e guardado para a `Fault`. Os métodos de
/// `errors.rs` são os mesmos, então a mensagem e o traço são os mesmos.
pub(super) fn replay(checker: &mut Checker, fault: Fault) {
    let outcome = match fault {
        Fault::Violation {
            current,
            successor,
            code,
            parameter,
        } => checker.do_next_set_err(&current, successor.as_ref(), code, parameter.as_deref()),
        Fault::Incomplete {
            current,
            successor,
            action,
        } => checker.do_next_set_err_incomplete(&current, &successor, &action),
        Fault::EvalFailed {
            current,
            successor,
            code,
            name,
            error,
        } => checker.do_next_eval_failed(&current, &successor, code, &name, &error),
        Fault::NextFailed { current, error } => {
            if thrown::is_eval_or_runtime(&error) {
                checker.do_next_failed(&current, &error)
            } else {
                checker.unexpected_failure(&current, &error, false);
                Ok(())
            }
        }
        Fault::LiveEval(error) => {
            checker.error_code = report::escaped(&error);
            checker.done = true;
            Ok(())
        }
        Fault::Limit => {
            checker.stopped_by_limit = true;
            checker.done = true;
            Ok(())
        }
    };
    if let Err(error) = outcome {
        checker.error_code = report::escaped(&error);
        checker.done = true;
    }
}
/// A classificação de `Worker.run` para uma exceção que saiu da geração dos sucessores.
pub(super) fn record_thrown(shared: &Shared, entry: &Entry, error: Thrown) {
    if thrown::is_limit(&error) {
        shared.fail(Fault::Limit);
    } else if thrown::is_stop(&error) {
        // A violação já foi guardada pelo `Adapter`.
    } else {
        shared.fail(Fault::NextFailed {
            current: entry.clone(),
            error,
        });
    }
}
