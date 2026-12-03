//! O avaliador novo (crate `tla-eval`) como `DumpProducer`: roda a busca em largura limitada sobre o
//! par spec e `.cfg` e escreve o dump no formato de `oracle-tools/EvalDump.java`.

use std::path::Path;

use tla_eval::dump::{eval_dump, EvalDumpRequest};

use crate::domain::dump::EvalLimits;
use crate::domain::ports::DumpProducer;

pub struct TlaEvalDumper;

impl DumpProducer for TlaEvalDumper {
    fn dump_of(&self, _text: &str) -> String {
        "#defect\to avaliador precisa do par spec e cfg\n".to_string()
    }

    fn dump_of_pair(&self, tla: &Path, cfg: &Path, _text: &str) -> String {
        eval_dump(EvalDumpRequest {
            tla: absolute(tla),
            cfg: absolute(cfg),
            max_states: EvalLimits::default().max_states,
        })
    }
}

fn absolute(path: &Path) -> std::path::PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}
