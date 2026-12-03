//! Caso de uso: rodar o oráculo (o jar pinado) sobre o corpus e gravar as saídas bruta e
//! normalizada de cada execução. Falhas sobem com contexto; nada é pulado em silêncio.

use std::path::PathBuf;

use super::{jar, selection};
use crate::domain::errors::{Result, XtaskError};
use crate::domain::normalizer::normalize_run;
use crate::domain::ports::{
    ArtifactStore, CorpusSource, DiskProbe, FileHasher, Sandboxer, SpecRunner,
};
use crate::domain::run::{RunRecord, RunSettings, RunStatus, Tool};
use crate::domain::spec_case::SpecCase;

pub struct OracleRun<'a> {
    pub corpus: &'a dyn CorpusSource,
    pub sandboxer: &'a dyn Sandboxer,
    pub runner: &'a dyn SpecRunner,
    pub store: &'a dyn ArtifactStore,
    pub hasher: &'a dyn FileHasher,
    pub disk: &'a dyn DiskProbe,
}

pub struct RunPlan {
    pub corpus_root: PathBuf,
    pub settings: RunSettings,
    pub repeat: u32,
    pub min_free_bytes: u64,
    pub disk_probe_path: PathBuf,
    pub filter: Option<String>,
    pub limit: Option<usize>,
}

pub enum Progress {
    JarVerified {
        sha256: String,
    },
    Selected {
        selected: usize,
        in_corpus: usize,
        unpaired: usize,
    },
    AttemptDone {
        index: usize,
        total: usize,
        id: String,
        attempt: u32,
        status: String,
        elapsed_ms: u128,
    },
}

/// Contagens por execução (cada tentativa conta uma vez).
#[derive(Debug, Default)]
pub struct Summary {
    pub selected: usize,
    pub unpaired: usize,
    pub exited: usize,
    pub timed_out: usize,
    pub signaled: usize,
    pub nondeterministic: Vec<String>,
}

impl OracleRun<'_> {
    pub fn execute(
        &self,
        plan: &RunPlan,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<Summary> {
        let sha256 = self.verify_jar(&plan.settings)?;
        on_progress(Progress::JarVerified { sha256 });

        let corpus = match plan.settings.tool {
            Tool::Tlc => self.corpus.discover(&plan.corpus_root)?,
            Tool::Sany => self.corpus.discover_tla(&plan.corpus_root)?,
        };
        let (in_corpus, unpaired) = (corpus.cases.len(), corpus.unpaired.len());
        let cases = select(corpus.cases, plan);
        on_progress(Progress::Selected {
            selected: cases.len(),
            in_corpus,
            unpaired,
        });

        let mut summary = Summary {
            selected: cases.len(),
            unpaired,
            ..Summary::default()
        };
        for (index, case) in cases.iter().enumerate() {
            self.run_case(index, cases.len(), case, plan, &mut summary, on_progress)?;
        }
        Ok(summary)
    }

    fn verify_jar(&self, settings: &RunSettings) -> Result<String> {
        jar::verify_pinned_jar(self.hasher, &settings.jar)
    }

    fn ensure_disk(&self, plan: &RunPlan) -> Result<()> {
        let free_bytes = self.disk.free_bytes(&plan.disk_probe_path)?;
        if free_bytes < plan.min_free_bytes {
            return Err(XtaskError::DiskLow {
                path: plan.disk_probe_path.clone(),
                free_bytes,
                required_bytes: plan.min_free_bytes,
            });
        }
        Ok(())
    }

    fn run_case(
        &self,
        index: usize,
        total: usize,
        case: &SpecCase,
        plan: &RunPlan,
        summary: &mut Summary,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<()> {
        let mut normalized_outputs = Vec::new();
        let mut all_exited = true;
        for attempt in 1..=plan.repeat {
            self.ensure_disk(plan)?;
            let sandbox = self.sandboxer.stage(case, attempt)?;
            let raw = self.runner.run(case, &sandbox, &plan.settings)?;
            let sandbox_dir = sandbox.dir.to_string_lossy().into_owned();
            let stderr_text = String::from_utf8_lossy(&raw.stderr).into_owned();
            let normalized = normalize_run(&raw.stdout_text(), &stderr_text, &sandbox_dir);
            let record = RunRecord {
                tool: plan.settings.tool,
                id: case.id.clone(),
                dir: case.dir.to_string_lossy().into_owned(),
                tla: case.tla.clone(),
                cfg: case.cfg.clone(),
                pairing: case.pairing,
                attempt,
                status: raw.status.clone(),
                elapsed_ms: raw.elapsed.as_millis(),
                sandbox_dir,
                stdout: raw.stdout_text(),
                stderr: String::from_utf8_lossy(&raw.stderr).into_owned(),
            };
            self.store.save(&record, &raw, &normalized)?;
            tally(summary, &raw.status);
            all_exited &= matches!(raw.status, RunStatus::Exited(_));
            normalized_outputs.push(normalized);
            on_progress(Progress::AttemptDone {
                index: index + 1,
                total,
                id: case.id.clone(),
                attempt,
                status: raw.status.label(),
                elapsed_ms: record.elapsed_ms,
            });
        }
        if plan.repeat > 1
            && all_exited
            && normalized_outputs.windows(2).any(|pair| pair[0] != pair[1])
        {
            summary.nondeterministic.push(case.id.clone());
        }
        Ok(())
    }
}

fn select(cases: Vec<SpecCase>, plan: &RunPlan) -> Vec<SpecCase> {
    selection::select(cases, plan.filter.as_deref(), plan.limit)
}

fn tally(summary: &mut Summary, status: &RunStatus) {
    match status {
        RunStatus::Exited(_) => summary.exited += 1,
        RunStatus::TimedOut => summary.timed_out += 1,
        RunStatus::Signaled => summary.signaled += 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::test_support::{
        FakeCorpus, FakeSandboxer, FixedDisk, FixedHasher, MemoryStore, ScriptedRunner,
    };
    use crate::domain::run::PINNED_JAR_SHA256;
    use std::time::Duration;

    const OK: &str = "Model checking completed. No error has been found.\n";

    fn plan(repeat: u32) -> RunPlan {
        RunPlan {
            corpus_root: PathBuf::from("/corpus"),
            settings: RunSettings {
                jar: PathBuf::from("/jar/tla2tools.jar"),
                java: "java".to_string(),
                timeout: Duration::from_secs(30),
                tool: Tool::Tlc,
                workers: 1,
                fp: 0,
                seed: 1,
                lncheck: None,
                asb_call: false,
            },
            repeat,
            min_free_bytes: 1000,
            disk_probe_path: PathBuf::from("/out"),
            filter: None,
            limit: None,
        }
    }

    struct Rig {
        corpus: FakeCorpus,
        sandboxer: FakeSandboxer,
        runner: ScriptedRunner,
        store: MemoryStore,
        hasher: FixedHasher,
        disk: FixedDisk,
    }

    impl Rig {
        fn new(ids: Vec<&'static str>, outputs: Vec<(RunStatus, &str)>) -> Self {
            Rig {
                corpus: FakeCorpus {
                    ids,
                    unpaired: vec!["orphan"],
                },
                sandboxer: FakeSandboxer,
                runner: ScriptedRunner::new(outputs),
                store: MemoryStore::default(),
                hasher: FixedHasher(PINNED_JAR_SHA256),
                disk: FixedDisk(10_000),
            }
        }

        fn execute(&self, plan: &RunPlan) -> Result<Summary> {
            OracleRun {
                corpus: &self.corpus,
                sandboxer: &self.sandboxer,
                runner: &self.runner,
                store: &self.store,
                hasher: &self.hasher,
                disk: &self.disk,
            }
            .execute(plan, &mut |_| {})
        }
    }

    #[test]
    fn refuses_a_jar_that_is_not_the_pinned_oracle() {
        let mut rig = Rig::new(vec!["A"], vec![]);
        rig.hasher = FixedHasher("deadbeef");
        let err = rig.execute(&plan(1)).expect_err("deveria recusar");
        assert!(matches!(err, XtaskError::JarHashMismatch { .. }));
        assert!(
            rig.runner.calls.borrow().is_empty(),
            "nada pode rodar com o jar errado"
        );
    }

    #[test]
    fn runs_every_case_and_stores_each_attempt() {
        let rig = Rig::new(
            vec!["A", "suite/B"],
            vec![
                (RunStatus::Exited(0), OK),
                (RunStatus::Exited(12), "Error: x\n"),
            ],
        );
        let summary = rig.execute(&plan(1)).expect("executar");
        assert_eq!(
            (summary.selected, summary.unpaired, summary.exited),
            (2, 1, 2)
        );
        let saved = rig.store.saved.borrow();
        assert_eq!(saved.len(), 2);
        assert_eq!(saved[1].id, "suite/B");
        assert_eq!(saved[1].status, RunStatus::Exited(12));
        assert_eq!(saved[0].sandbox_dir, "/sb/sandbox/A/attempt-1");
    }

    #[test]
    fn repeat_flags_only_the_case_whose_normalized_output_changes() {
        let rig = Rig::new(
            vec!["Flaky", "Stable"],
            vec![
                (RunStatus::Exited(0), "1 states generated\n"),
                (RunStatus::Exited(0), "2 states generated\n"),
                (RunStatus::Exited(0), OK),
                (RunStatus::Exited(0), OK),
            ],
        );
        let summary = rig.execute(&plan(2)).expect("executar");
        assert_eq!(summary.nondeterministic, ["Flaky"]);
        assert_eq!(rig.store.saved.borrow().len(), 4);
    }

    #[test]
    fn volatile_fields_alone_do_not_count_as_nondeterminism() {
        let rig = Rig::new(
            vec!["A"],
            vec![
                (RunStatus::Exited(0), "Starting... (2026-10-17 18:18:00)\n"),
                (RunStatus::Exited(0), "Starting... (2026-10-17 18:19:41)\n"),
            ],
        );
        assert!(rig
            .execute(&plan(2))
            .expect("executar")
            .nondeterministic
            .is_empty());
    }

    #[test]
    fn timeouts_are_counted_and_skipped_by_the_determinism_check() {
        let rig = Rig::new(
            vec!["Slow"],
            vec![
                (RunStatus::TimedOut, "partial 1\n"),
                (RunStatus::TimedOut, "partial 2\n"),
            ],
        );
        let summary = rig.execute(&plan(2)).expect("executar");
        assert_eq!(summary.timed_out, 2);
        assert!(summary.nondeterministic.is_empty());
    }

    #[test]
    fn aborts_before_running_when_the_disk_is_low() {
        let mut rig = Rig::new(vec!["A"], vec![]);
        rig.disk = FixedDisk(10);
        let err = rig.execute(&plan(1)).expect_err("deveria abortar");
        assert!(matches!(
            err,
            XtaskError::DiskLow {
                free_bytes: 10,
                required_bytes: 1000,
                ..
            }
        ));
        assert!(rig.runner.calls.borrow().is_empty());
    }

    #[test]
    fn filter_and_limit_narrow_the_selection() {
        let rig = Rig::new(
            vec!["suite/A", "suite/B", "pcal/C"],
            vec![(RunStatus::Exited(0), OK)],
        );
        let mut narrowed = plan(1);
        narrowed.filter = Some("suite/".to_string());
        narrowed.limit = Some(1);
        let summary = rig.execute(&narrowed).expect("executar");
        assert_eq!(summary.selected, 1);
        assert_eq!(*rig.runner.calls.borrow(), ["suite/A"]);
    }

    #[test]
    fn filter_accepts_several_comma_separated_parts() {
        let rig = Rig::new(
            vec!["suite/A", "suite/B", "pcal/C", "root"],
            vec![(RunStatus::Exited(0), OK), (RunStatus::Exited(0), OK)],
        );
        let mut several = plan(1);
        several.filter = Some("suite/B,,pcal/".to_string());
        let summary = rig.execute(&several).expect("executar");
        assert_eq!(summary.selected, 2);
        assert_eq!(*rig.runner.calls.borrow(), ["suite/B", "pcal/C"]);
    }
}
