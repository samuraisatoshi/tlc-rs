//! A exceção de Java que o avaliador lançou, vista como o `MP` a imprime: a classe, a mensagem e o `toString`.

use tla_value::error::{java_class_of_panic, java_message, ErrorClass, Thrown, ValueError};

/// A mensagem (`getMessage`). Uma interrupção da exploração não tem mensagem.
pub(crate) fn message(thrown: &Thrown) -> Option<String> {
    match thrown {
        Thrown::Error(error) if error.class == ErrorClass::Stop => None,
        Thrown::Error(error) => Some(error.message.clone()),
        Thrown::Panic(payload) => Some(java_message(payload.as_ref())),
    }
}

/// O nome da classe da exceção de Java.
pub(crate) fn java_class(thrown: &Thrown) -> String {
    match thrown {
        Thrown::Error(error) => error.class.java_name().to_string(),
        Thrown::Panic(payload) => format!("java.lang.{}", java_class_of_panic(payload.as_ref())),
    }
}

/// A classe como `ECGeneralMsg` a mostra: `TLCRuntimeException` se disfarça de `RuntimeException`
/// para não mudar o que aparece ao usuário.
pub(crate) fn displayed_class(thrown: &Thrown) -> String {
    match thrown {
        Thrown::Error(error) if error.class == ErrorClass::TlcRuntime => {
            "java.lang.RuntimeException".to_string()
        }
        other => java_class(other),
    }
}

/// `Throwable.toString()`: a classe, e `: mensagem` se há mensagem.
pub(crate) fn to_string(thrown: &Thrown) -> String {
    match message(thrown) {
        Some(text) => format!("{}: {text}", java_class(thrown)),
        None => java_class(thrown),
    }
}

/// O que um `catch (Exception e)` seguido de `throw new RuntimeException(e)` deixa: a classe
/// embrulho, com o `toString` da causa como mensagem.
pub(crate) fn wrapped_message(cause: &Thrown) -> String {
    to_string(cause)
}

/// A exceção é uma `FingerprintException`: passou por valores marcados com a expressão de origem,
/// e a causa (a mensagem dela) é o que o jar escreve depois de `Reason:`.
pub(crate) fn fingerprint(thrown: &Thrown) -> Option<&ValueError> {
    match thrown {
        Thrown::Error(error) if error.class == ErrorClass::Fingerprint => Some(error),
        _ => None,
    }
}

/// A exceção é um `EvalException` e leva o código de erro dele.
pub(crate) fn eval_code(thrown: &Thrown) -> Option<i32> {
    match thrown {
        Thrown::Error(error) if error.class == ErrorClass::Eval => Some(error.code),
        _ => None,
    }
}

/// A exceção é uma das que `Worker.run` captura sem embrulho: `TLCRuntimeException` ou
/// `EvalException`.
pub(crate) fn is_eval_or_runtime(thrown: &Thrown) -> bool {
    matches!(
        thrown,
        Thrown::Error(error)
            if matches!(error.class, ErrorClass::Eval | ErrorClass::TlcRuntime)
    )
}

/// A interrupção da exploração que o avaliador deixa passar sem capturar.
pub(crate) fn is_stop(thrown: &Thrown) -> bool {
    matches!(thrown, Thrown::Error(error) if error.class == ErrorClass::Stop)
}

/// O limite de execução (card 019) levantou a bandeira e o avaliador devolveu a parada.
pub(crate) fn is_limit(thrown: &Thrown) -> bool {
    matches!(thrown, Thrown::Error(error) if error.class == ErrorClass::LimitReached)
}
