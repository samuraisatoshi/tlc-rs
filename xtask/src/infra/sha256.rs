//! SHA-256 para conferir o jar pinado e os dumps de tokens: o algoritmo mora no crate `tla-seal`
//! (compartilhado com o `tlc-rs`); aqui ficam os adaptadores das portas do `xtask`.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use tla_seal::{to_hex, Sha256};

use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::{FileHasher, TextDigest};

/// SHA-256 de um buffer em memória, em hexadecimal minúsculo.
pub fn sha256_hex_of(data: &[u8]) -> String {
    tla_seal::sha256_hex(data)
}

/// O SHA-256 de um texto (seus bytes UTF-8).
pub struct Sha256Text;

impl TextDigest for Sha256Text {
    fn sha256_hex_of_text(&self, text: &str) -> String {
        sha256_hex_of(text.as_bytes())
    }
}

/// Lê o arquivo em blocos de 64 KiB, sem carregá-lo inteiro na memória.
pub struct FsHasher;

impl FileHasher for FsHasher {
    fn sha256_hex(&self, path: &Path) -> Result<String> {
        let context = format!("calculando o SHA-256 de {}", path.display());
        let mut file = File::open(path).map_err(|e| XtaskError::io(context.clone(), e))?;
        let mut hasher = Sha256::new();
        let mut buffer = vec![0u8; 64 * 1024];
        loop {
            let read = file
                .read(&mut buffer)
                .map_err(|e| XtaskError::io(context.clone(), e))?;
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
        }
        Ok(to_hex(&hasher.finish()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_adapters_use_the_shared_algorithm() {
        assert_eq!(
            sha256_hex_of(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            Sha256Text.sha256_hex_of_text("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn the_file_hasher_reads_in_blocks_and_matches_the_buffer_hash() {
        let dir = std::env::temp_dir().join(format!("xtask-sha-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("data.bin");
        let data: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
        std::fs::write(&path, &data).unwrap();
        assert_eq!(FsHasher.sha256_hex(&path).unwrap(), sha256_hex_of(&data));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
