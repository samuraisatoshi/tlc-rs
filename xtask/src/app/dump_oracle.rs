//! Caso de uso: pedir ao jar pinado o dump de cada arquivo do corpus (os tokens de cada `.tla` ou
//! o que o leitor de configuração lê de cada `.cfg`). O resultado é o gabarito com que a
//! implementação nova é comparada.

use std::path::PathBuf;
use std::time::Duration;

use super::dump_cases::{cfg_path, discover, source_path};
use super::{jar, selection};
use crate::domain::dump::{DumpInput, DumpKind, DumpRequest, EvalLimits};
use crate::domain::errors::Result;
use crate::domain::ports::{CorpusSource, DumpOracle, FileHasher};

pub struct DumpOracleRun<'a> {
    pub corpus: &'a dyn CorpusSource,
    pub oracle: &'a dyn DumpOracle,
    pub hasher: &'a dyn FileHasher,
}

pub struct DumpOraclePlan {
    pub kind: DumpKind,
    pub corpus_root: PathBuf,
    pub jar: PathBuf,
    pub java: String,
    pub tool_dir: PathBuf,
    pub out_dir: PathBuf,
    pub timeout: Duration,
    pub filter: Option<String>,
    pub limit: Option<usize>,
    /// Só a avaliação usa estes limites.
    pub eval: EvalLimits,
}

impl DumpOracleRun<'_> {
    /// Devolve quantos arquivos tiveram o dump gravado.
    pub fn execute(&self, plan: &DumpOraclePlan) -> Result<usize> {
        jar::verify_pinned_jar(self.hasher, &plan.jar)?;
        let cases = discover(self.corpus, plan.kind, &plan.corpus_root)?;
        let cases = selection::select(cases, plan.filter.as_deref(), plan.limit);
        let inputs: Vec<DumpInput> = cases
            .iter()
            .map(|case| DumpInput {
                id: case.id.clone(),
                path: source_path(plan.kind, case),
                cfg: cfg_path(plan.kind, case),
            })
            .collect();
        let count = inputs.len();
        self.oracle.dump(&DumpRequest {
            kind: plan.kind,
            jar: plan.jar.clone(),
            java: plan.java.clone(),
            tool_dir: plan.tool_dir.clone(),
            inputs,
            out_dir: plan.out_dir.clone(),
            timeout: plan.timeout,
            eval: plan.eval,
        })?;
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::test_support::{FakeCorpus, FixedHasher};
    use crate::domain::run::PINNED_JAR_SHA256;
    use std::cell::RefCell;

    #[derive(Default)]
    struct RecordingOracle {
        requests: RefCell<Vec<DumpRequest>>,
    }

    impl DumpOracle for RecordingOracle {
        fn dump(&self, request: &DumpRequest) -> Result<()> {
            self.requests.borrow_mut().push(request.clone());
            Ok(())
        }
    }

    fn plan(kind: DumpKind) -> DumpOraclePlan {
        DumpOraclePlan {
            kind,
            corpus_root: PathBuf::from("/corpus"),
            jar: PathBuf::from("/jar/tla2tools.jar"),
            java: "java".to_string(),
            tool_dir: PathBuf::from("/tools"),
            out_dir: PathBuf::from("/out"),
            timeout: Duration::from_secs(60),
            filter: None,
            limit: None,
            eval: EvalLimits::default(),
        }
    }

    static PINNED: FixedHasher = FixedHasher(PINNED_JAR_SHA256);
    static OTHER: FixedHasher = FixedHasher("00ff");

    fn run<'a>(
        corpus: &'a FakeCorpus,
        oracle: &'a RecordingOracle,
        hasher: &'a FixedHasher,
    ) -> DumpOracleRun<'a> {
        DumpOracleRun {
            corpus,
            oracle,
            hasher,
        }
    }

    #[test]
    fn the_token_dump_reads_every_tla_and_the_config_dump_every_cfg() {
        let corpus = FakeCorpus {
            ids: vec!["A", "B"],
            unpaired: vec!["orphan"],
        };
        let oracle = RecordingOracle::default();
        let run = run(&corpus, &oracle, &PINNED);
        assert_eq!(run.execute(&plan(DumpKind::Tokens)).expect("tokens"), 2);
        assert_eq!(
            run.execute(&plan(DumpKind::Config)).expect("configuração"),
            2
        );
        let requests = oracle.requests.borrow();
        let path = |request: usize, input: usize| requests[request].inputs[input].path.clone();
        assert_eq!(path(0, 1), PathBuf::from("/corpus/B.tla"));
        assert_eq!(path(1, 1), PathBuf::from("/corpus/B.cfg"));
        assert_eq!(requests[1].kind, DumpKind::Config);
    }

    #[test]
    fn the_eval_dump_reads_each_tla_with_its_paired_cfg() {
        let corpus = FakeCorpus {
            ids: vec!["A", "sub/B"],
            unpaired: vec!["orphan"],
        };
        let oracle = RecordingOracle::default();
        let mut plan = plan(DumpKind::Eval);
        plan.eval = EvalLimits {
            max_states: 50,
            ..EvalLimits::default()
        };
        assert_eq!(
            run(&corpus, &oracle, &PINNED)
                .execute(&plan)
                .expect("avaliação"),
            2
        );
        let requests = oracle.requests.borrow();
        let input = &requests[0].inputs[1];
        assert_eq!(input.path, PathBuf::from("/corpus/B.tla"));
        assert_eq!(input.cfg, Some(PathBuf::from("/corpus/B.cfg")));
        assert_eq!(requests[0].eval.max_states, 50);
    }

    #[test]
    fn the_other_dumps_carry_no_cfg_path() {
        let corpus = FakeCorpus {
            ids: vec!["A"],
            unpaired: vec![],
        };
        let oracle = RecordingOracle::default();
        run(&corpus, &oracle, &PINNED)
            .execute(&plan(DumpKind::Tokens))
            .expect("tokens");
        assert_eq!(oracle.requests.borrow()[0].inputs[0].cfg, None);
    }

    #[test]
    fn a_jar_that_is_not_the_pinned_one_stops_before_the_oracle_runs() {
        let corpus = FakeCorpus {
            ids: vec!["A"],
            unpaired: vec![],
        };
        let oracle = RecordingOracle::default();
        assert!(run(&corpus, &oracle, &OTHER)
            .execute(&plan(DumpKind::Tokens))
            .is_err());
        assert!(oracle.requests.borrow().is_empty());
    }

    #[test]
    fn the_filter_and_the_limit_narrow_the_request() {
        let corpus = FakeCorpus {
            ids: vec!["A", "B", "C"],
            unpaired: vec![],
        };
        let oracle = RecordingOracle::default();
        let mut narrowed = plan(DumpKind::Tokens);
        narrowed.filter = Some("B,C".to_string());
        narrowed.limit = Some(1);
        assert_eq!(
            run(&corpus, &oracle, &PINNED)
                .execute(&narrowed)
                .expect("execução"),
            1
        );
        assert_eq!(oracle.requests.borrow()[0].inputs[0].id, "B");
    }
}
