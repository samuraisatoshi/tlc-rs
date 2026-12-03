//! Espaço livre em disco, lido do `df -Pk` (formato POSIX, em blocos de 1 KiB).

use std::io;
use std::path::Path;
use std::process::Command;

use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::DiskProbe;

pub struct DfProbe;

impl DiskProbe for DfProbe {
    fn free_bytes(&self, path: &Path) -> Result<u64> {
        let context = format!("df -Pk {}", path.display());
        let output = Command::new("df")
            .arg("-Pk")
            .arg(path)
            .output()
            .map_err(|source| XtaskError::Spawn {
                context: context.clone(),
                source,
            })?;
        if !output.status.success() {
            let reason = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(XtaskError::io(context, io::Error::other(reason)));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        parse_available_kib(&text)
            .map(|kib| kib * 1024)
            .ok_or_else(|| XtaskError::io(context, io::Error::other("saída inesperada do df")))
    }
}

/// Quarta coluna (Available) da segunda linha: `Filesystem 1024-blocks Used Available ...`.
fn parse_available_kib(text: &str) -> Option<u64> {
    text.lines().nth(1)?.split_whitespace().nth(3)?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_posix_df_layout() {
        let sample = "Filesystem    1024-blocks      Used Available Capacity  Mounted on\n/dev/disk3s1  971350180 896000000  33554432    97%    /System/Volumes/Data\n";
        assert_eq!(parse_available_kib(sample), Some(33_554_432));
    }

    #[test]
    fn unexpected_layout_yields_none() {
        assert_eq!(parse_available_kib("only one line"), None);
        assert_eq!(parse_available_kib("h\nfs 1 2 notanumber 4 /"), None);
    }

    #[test]
    fn the_real_df_reports_some_free_space_for_this_folder() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(DfProbe.free_bytes(here).expect("df") > 0);
    }
}
