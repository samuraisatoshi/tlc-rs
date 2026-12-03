//! A retenção automática do histórico (card CD-TLARS-020): depois de cada execução guardada, apaga as mais antigas até caberem no número e no tamanho pedidos, e as execuções incompletas com mais de um dia. Nunca apaga a execução que acabou de ser guardada nem uma em andamento.

use std::path::Path;

use super::home::Home;
use super::id::unix_of;
use super::runs::{remove_incomplete, remove_saved, scan};

/// Uma execução incompleta com mais de um dia é lixo de um processo que morreu.
const STALE_SECONDS: i64 = 86_400;

/// Quanto histórico se mantém; sem valor, nada é apagado por aqui.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Retention {
    /// O número de execuções guardadas que ficam (as mais recentes), no mínimo 1.
    pub keep: Option<usize>,
    /// O total de bytes de saída guardada que fica.
    pub max_bytes: Option<u64>,
}

impl Retention {
    pub fn any(&self) -> bool {
        self.keep.is_some() || self.max_bytes.is_some()
    }
}

/// Aplica a retenção e devolve os avisos do que não se conseguiu apagar. `protect` é a pasta da
/// execução recém-guardada, que não se apaga.
pub fn apply(home: &Home, policy: &Retention, protect: &Path, now_unix: i64) -> Vec<String> {
    let mut warnings = Vec::new();
    let found = match scan(home) {
        Ok(found) => found,
        Err(problem) => return vec![problem],
    };
    for run in &found.incomplete {
        let stale = unix_of(&run.id).is_some_and(|started| now_unix - started > STALE_SECONDS);
        if stale {
            if let Err(problem) = remove_incomplete(home, run) {
                warnings.push(problem);
            }
        }
    }
    if !policy.any() {
        return warnings;
    }
    let mut count = found.saved.len();
    let mut total: u64 = found.saved.iter().map(|run| run.meta.number("bytes")).sum();
    for run in found.saved.iter().filter(|run| run.dir != protect) {
        let too_many = policy.keep.is_some_and(|keep| count > keep);
        let too_big = policy.max_bytes.is_some_and(|max| total > max);
        if !too_many && !too_big {
            break;
        }
        match remove_saved(home, run) {
            Ok(_) => {
                count -= 1;
                total = total.saturating_sub(run.meta.number("bytes"));
            }
            Err(problem) => warnings.push(problem),
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::testing::Sandbox;

    const HASH: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

    fn saved_with_bytes(sandbox: &Sandbox, id: &str, bytes: u64) -> std::path::PathBuf {
        let dir = sandbox.saved(HASH, id, 1);
        let mut meta = crate::history::meta::Meta::new();
        meta.set("hash", HASH);
        meta.set("bytes", &bytes.to_string());
        std::fs::write(dir.join("meta.tsv"), meta.render()).unwrap();
        dir
    }

    fn ids(home: &Home) -> Vec<String> {
        scan(home)
            .unwrap()
            .saved
            .into_iter()
            .map(|r| r.id)
            .collect()
    }

    #[test]
    fn keep_removes_the_oldest_and_never_the_protected_run() {
        let sandbox = Sandbox::new("keep");
        saved_with_bytes(&sandbox, "20261026T010000Z-1", 10);
        saved_with_bytes(&sandbox, "20261026T020000Z-2", 10);
        saved_with_bytes(&sandbox, "20261026T030000Z-3", 10);
        let newest = sandbox
            .home
            .runs_dir()
            .join(HASH)
            .join("20261026T030000Z-3");
        let policy = Retention {
            keep: Some(2),
            max_bytes: None,
        };
        let warnings = apply(&sandbox.home, &policy, &newest, 1_792_950_146);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(
            ids(&sandbox.home),
            ["20261026T020000Z-2", "20261026T030000Z-3"]
        );
        let one = Retention {
            keep: Some(1),
            max_bytes: None,
        };
        apply(&sandbox.home, &one, &newest, 1_792_950_146);
        assert_eq!(ids(&sandbox.home), ["20261026T030000Z-3"]);
    }

    #[test]
    fn the_protected_run_stays_even_when_it_alone_is_over_the_size() {
        let sandbox = Sandbox::new("size");
        saved_with_bytes(&sandbox, "20261026T010000Z-1", 400);
        saved_with_bytes(&sandbox, "20261026T020000Z-2", 400);
        let newest = sandbox
            .home
            .runs_dir()
            .join(HASH)
            .join("20261026T020000Z-2");
        let policy = Retention {
            keep: None,
            max_bytes: Some(100),
        };
        apply(&sandbox.home, &policy, &newest, 1_792_950_146);
        assert_eq!(ids(&sandbox.home), ["20261026T020000Z-2"]);
    }

    #[test]
    fn the_size_limit_stops_as_soon_as_the_total_fits() {
        let sandbox = Sandbox::new("fits");
        for (n, id) in [
            "20261026T010000Z-1",
            "20261026T020000Z-2",
            "20261026T030000Z-3",
            "20261026T040000Z-4",
        ]
        .iter()
        .enumerate()
        {
            saved_with_bytes(&sandbox, id, 100 + n as u64);
        }
        let newest = sandbox
            .home
            .runs_dir()
            .join(HASH)
            .join("20261026T040000Z-4");
        let policy = Retention {
            keep: None,
            max_bytes: Some(250),
        };
        apply(&sandbox.home, &policy, &newest, 1_792_950_146);
        assert_eq!(
            ids(&sandbox.home),
            ["20261026T030000Z-3", "20261026T040000Z-4"]
        );
    }

    #[test]
    fn without_limits_saved_runs_stay_and_only_stale_incomplete_ones_go() {
        let sandbox = Sandbox::new("stale");
        saved_with_bytes(&sandbox, "20200101T000000Z-1", 10);
        // Uma incompleta antiga (sem trava) e uma recente (sem trava): só a antiga sai.
        sandbox.incoming("20200101T000000Z-2", false);
        sandbox.incoming("20261026T020000Z-3", false);
        let protect = sandbox.home.runs_dir().join(HASH).join("nothing");
        let warnings = apply(
            &sandbox.home,
            &Retention::default(),
            &protect,
            1_792_950_146 - 3600,
        );
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(ids(&sandbox.home), ["20200101T000000Z-1"]);
        let left = scan(&sandbox.home).unwrap();
        let incomplete: Vec<&str> = left.incomplete.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(incomplete, ["20261026T020000Z-3"]);
    }

    #[test]
    fn a_running_execution_is_never_touched_however_old() {
        let sandbox = Sandbox::new("alive");
        let _held = sandbox.incoming("20200101T000000Z-9", true);
        let protect = sandbox.home.runs_dir().join(HASH).join("nothing");
        apply(
            &sandbox.home,
            &Retention::default(),
            &protect,
            1_792_950_146,
        );
        assert_eq!(scan(&sandbox.home).unwrap().running.len(), 1);
    }
}
