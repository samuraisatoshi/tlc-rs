//! A conferência do jar: nenhuma medição vale se o jar não for o pinado.

use std::path::Path;

use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::FileHasher;
use crate::domain::run::PINNED_JAR_SHA256;

/// Confere o SHA-256 do jar contra o pinado e devolve o hash.
pub fn verify_pinned_jar(hasher: &dyn FileHasher, jar: &Path) -> Result<String> {
    let actual = hasher.sha256_hex(jar)?;
    if actual != PINNED_JAR_SHA256 {
        return Err(XtaskError::JarHashMismatch {
            path: jar.to_path_buf(),
            expected: PINNED_JAR_SHA256.to_string(),
            actual,
        });
    }
    Ok(actual)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::test_support::FixedHasher;

    #[test]
    fn the_pinned_hash_passes_and_any_other_is_refused_with_both_hashes() {
        let jar = Path::new("/jar/tla2tools.jar");
        assert_eq!(
            verify_pinned_jar(&FixedHasher(PINNED_JAR_SHA256), jar).expect("o pinado passa"),
            PINNED_JAR_SHA256
        );
        let error = verify_pinned_jar(&FixedHasher("00ff"), jar).expect_err("outro hash");
        let message = error.to_string();
        assert!(
            message.contains("00ff") && message.contains(PINNED_JAR_SHA256),
            "{message}"
        );
    }
}
