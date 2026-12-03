//! Camada de infraestrutura: implementações das portas do domínio sobre a biblioteca padrão.

pub mod disk;
pub mod fs_corpus;
pub mod fs_fetch;
pub mod fs_fixtures;
pub mod fs_mutants;
pub mod fs_probe;
pub mod fs_sandbox;
pub mod fs_store;
pub mod fs_text;
pub mod java_dump_oracle;
pub mod java_spec_oracle;
pub mod java_version;
pub mod process_fetch;
pub mod process_limits;
pub mod process_runner;
pub mod program_runner;
pub mod sha256;
pub mod tla_check;
pub mod tla_config_reader;
pub mod tla_eval;
pub mod tla_parser;
pub mod tla_sema;
pub mod tla_tokenizer;
pub mod value_script;

/// Pasta única e vazia dentro de `target/` (ignorado pelo git) para os testes de E/S. Os testes
/// não sabem apagar a pasta que pedem, então a primeira chamada de cada execução varre as de
/// execuções anteriores (as com mais de uma hora, para não pisar numa execução em andamento).
#[cfg(test)]
pub(crate) fn scratch_dir(label: &str) -> std::path::PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Once;
    static NEXT: AtomicU32 = AtomicU32::new(0);
    static SWEEP: Once = Once::new();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("target")
        .join("test-scratch");
    SWEEP.call_once(|| sweep_stale(&root));
    let unique = format!(
        "{label}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    let dir = root.join(unique);
    std::fs::create_dir_all(&dir).expect("criar a pasta temporária do teste");
    dir
}

/// Apaga as pastas de `root` não modificadas há mais de uma hora; o que não der para apagar fica.
#[cfg(test)]
fn sweep_stale(root: &std::path::Path) {
    const ONE_HOUR: std::time::Duration = std::time::Duration::from_secs(3600);
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let old = entry
            .metadata()
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age > ONE_HOUR);
        if old {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}
