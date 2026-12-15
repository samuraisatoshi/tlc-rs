use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MetalError {
    Unsupported(String),
    Compile(String),
    Device(String),
    Emit(String),
}

impl fmt::Display for MetalError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MetalError::Unsupported(text)
            | MetalError::Compile(text)
            | MetalError::Device(text)
            | MetalError::Emit(text) => out.write_str(text),
        }
    }
}

impl std::error::Error for MetalError {}

pub type MetalResult<T> = Result<T, MetalError>;
