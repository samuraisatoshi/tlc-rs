//! Leitura de arquivos de texto do corpus. Bytes que não são UTF-8 válido viram o caractere
//! de substituição; isso só afeta a detecção de recursos, nunca a execução do oráculo.

use std::fs;
use std::path::Path;

use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::TextReader;

pub struct FsText;

impl TextReader for FsText {
    fn read_text(&self, path: &Path) -> Result<String> {
        let bytes =
            fs::read(path).map_err(|e| XtaskError::io(format!("lendo {}", path.display()), e))?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::scratch_dir;

    #[test]
    fn reads_text_and_tolerates_invalid_utf8() {
        let dir = scratch_dir("text");
        fs::write(dir.join("ok.tla"), "ação").expect("gravar");
        fs::write(dir.join("latin1.tla"), [b'a', 0xE7, b'b']).expect("gravar");
        assert_eq!(FsText.read_text(&dir.join("ok.tla")).expect("ler"), "ação");
        assert_eq!(
            FsText.read_text(&dir.join("latin1.tla")).expect("ler"),
            "a\u{FFFD}b"
        );
    }

    #[test]
    fn a_missing_file_is_an_error_with_context() {
        let missing = scratch_dir("text-missing").join("nada.tla");
        let err = FsText.read_text(&missing).expect_err("deveria falhar");
        assert!(err.to_string().contains("nada.tla"));
    }
}
