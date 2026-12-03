//! O verificador novo (crate `tla-check`) como `DumpProducer`: roda a busca em largura sobre o par
//! spec e `.cfg` e escreve o resumo canônico da busca, o mesmo texto que `check-oracle` extrai da
//! saída do jar.

use std::path::{Path, PathBuf};

use tla_check::{check_spec, CheckRequest, Defect};

use crate::domain::ports::DumpProducer;
use crate::domain::run::RunStatus;
use crate::domain::search_summary::summarize;

pub struct TlaCheckSummary;

impl DumpProducer for TlaCheckSummary {
    fn dump_of(&self, _text: &str) -> String {
        "status defect\nmessage o verificador precisa do par spec e cfg\nend\n".to_string()
    }

    fn dump_of_pair(&self, tla: &Path, cfg: &Path, _text: &str) -> String {
        let tla = absolute(tla);
        let spec_dir = tla
            .parent()
            .map(|dir| dir.display().to_string())
            .unwrap_or_default();
        let progress = std::env::var_os("TLARS_PROGRESS").is_some();
        let started = std::time::Instant::now();
        if progress {
            eprintln!("[check] {}", tla.display());
        }
        let run = match check_spec(CheckRequest {
            tla,
            cfg: absolute(cfg),
        }) {
            Ok(run) => run,
            Err(Defect(message)) => {
                let first_line = message.lines().next().unwrap_or_default();
                return format!("status defect\nmessage {first_line}\nend\n");
            }
        };
        if progress {
            eprintln!("[check] pronto em {:.1}s", started.elapsed().as_secs_f32());
        }
        let stdout = run.output.join("\n");
        summarize(&RunStatus::Exited(run.exit_status), &stdout, &spec_dir).render()
    }
}

fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}
