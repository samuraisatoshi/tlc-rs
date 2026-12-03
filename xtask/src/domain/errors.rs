//! Erros do xtask. Cada variante carrega o contexto de onde e por que falhou.

use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub enum XtaskError {
    Usage(String),
    Io {
        context: String,
        source: io::Error,
    },
    Spawn {
        context: String,
        source: io::Error,
    },
    JarHashMismatch {
        path: PathBuf,
        expected: String,
        actual: String,
    },
    DiskLow {
        path: PathBuf,
        free_bytes: u64,
        required_bytes: u64,
    },
    Corpus(String),
    /// O diagnóstico do ambiente reprovou: falta algo essencial para as réguas.
    Doctor(String),
    Process(String),
}

pub type Result<T> = std::result::Result<T, XtaskError>;

impl XtaskError {
    pub fn io(context: impl Into<String>, source: io::Error) -> Self {
        XtaskError::Io {
            context: context.into(),
            source,
        }
    }

    pub fn exit_code(&self) -> i32 {
        match self {
            XtaskError::Usage(_) => 2,
            _ => 1,
        }
    }
}

impl fmt::Display for XtaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            XtaskError::Usage(msg) => write!(f, "uso incorreto: {msg}"),
            XtaskError::Io { context, source } => write!(f, "{context}: {source}"),
            XtaskError::Spawn { context, source } => {
                write!(f, "não foi possível iniciar o processo ({context}): {source}")
            }
            XtaskError::JarHashMismatch { path, expected, actual } => write!(
                f,
                "o jar {} não é o oráculo pinado: SHA-256 esperado {expected}, obtido {actual}",
                path.display()
            ),
            XtaskError::DiskLow { path, free_bytes, required_bytes } => write!(
                f,
                "pouco espaço livre em {}: {free_bytes} bytes livres, mínimo exigido {required_bytes}",
                path.display()
            ),
            XtaskError::Corpus(msg) => write!(f, "corpus: {msg}"),
            XtaskError::Doctor(msg) => write!(f, "doctor: {msg}"),
            XtaskError::Process(msg) => write!(f, "processo: {msg}"),
        }
    }
}

impl std::error::Error for XtaskError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            XtaskError::Io { source, .. } | XtaskError::Spawn { source, .. } => Some(source),
            _ => None,
        }
    }
}
