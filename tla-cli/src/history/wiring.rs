//! A ligação do histórico ao programa (card CD-TLARS-020): começar o gravador antes da primeira linha, fechá-lo depois da última, e o gancho que a parada rígida chama para fechar a execução antes de encerrar o processo. O histórico nunca muda a saída nem o código de saída: o que falha vira uma linha no erro padrão.

use tla_msg::sink;

use super::recorder::{Finish, Recorder, Request, Settings};
use crate::options::RunOptions;
use crate::watchdog::BeforeExit;

/// Começa a gravar a execução de `options` (a linha de comando é `args`).
pub fn begin(
    settings: &Settings,
    args: &[String],
    options: &RunOptions,
) -> Result<Recorder, String> {
    Recorder::begin(
        settings,
        Request {
            args: args.to_vec(),
            spec: options.main_file.clone(),
            hashed: options.hashed.clone(),
            release: crate::RELEASE.to_string(),
        },
    )
}

/// Fecha a execução depois da última linha escrita: desliga a cópia, grava o `meta.tsv`, move a
/// pasta e aplica a retenção. O que não deu certo vai ao erro padrão, sem mexer no resultado.
pub fn finish(recorder: Option<Recorder>, finish: Finish) {
    let Some(recorder) = recorder else {
        return;
    };
    sink::set_tee(None);
    match recorder.finish(finish) {
        Ok(stored) => {
            for warning in stored.warnings {
                eprintln!("tlc-rs: history: {warning}");
            }
        }
        Err(problem) => eprintln!("tlc-rs: the history of this run was not saved: {problem}"),
    }
}

/// O que a parada rígida faz antes de encerrar o processo: grava no histórico as linhas que vai
/// escrever e fecha a execução como parada pelo limite.
pub fn hard_stop_hook(recorder: Recorder) -> BeforeExit {
    Box::new(move |hit| {
        let lines = crate::watchdog::hard_stop_lines(hit);
        if let Err(problem) = recorder.finish_hard(&lines, hit.kind.label()) {
            eprintln!("tlc-rs: the history of this run was not saved: {problem}");
        }
    })
}
