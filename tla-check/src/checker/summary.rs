//! O resumo do fim da busca: os totais, a profundidade e o grau de saída, na ordem do jar.
//!
//! Derivado de `tlc2/tool/ModelChecker.java` (`printSummary` e `printProgresStats`) do TLA+ Tools,
//! tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE.

use tla_msg::ec;

use super::Checker;
use crate::report;

impl Checker {
    /// `ModelChecker.printSummary(success, startTime)`: os totais e, se a busca "teve sucesso", a
    /// profundidade.
    pub(crate) fn print_summary(&self, success: bool) {
        if self.coverage {
            tla_eval::coverage::report();
        }
        if self.tool_mode {
            self.print_progress_stats();
        }
        report::totals(
            self.total_generated(),
            self.fps.len(),
            self.reporting_queue(),
        );

        if success {
            report::depth(self.depth_for_reporting());
            report::outdegree(&self.outdegree);
        }
    }

    /// `trace.getLevelForReporting()`: o maior nível escrito. Uma execução retomada conta só o que
    /// ela mesma escreveu (`Worker.maxLevel` começa em zero), com o piso de 1 do jar.
    pub(crate) fn depth_for_reporting(&self) -> u32 {
        if self.recovered {
            self.run_max_level.max(1)
        } else {
            self.trace.max_level()
        }
    }

    /// Os estados na fila como `ModelChecker.printSummary` os lê (`theStateQueue.size()`): com N
    /// workers, os outros N-1 já tiraram um estado cada da fila quando um deles acha o erro e o
    /// `doNextSetErr` encerra a fila (`finishAll`); quem já saiu não volta. Medido no jar pinado,
    /// numa fila de 4: 3, 2, 1 e 0 estados para 1, 2, 3 e 4 workers. A busca aqui é sequencial, e o
    /// resumo desconta esses estados em voo; uma busca que drenou a fila (sucesso, `TLCSet`) ou uma
    /// falha nos estados iniciais (sem worker) relatam a fila como ela está.
    pub(crate) fn reporting_queue(&self) -> usize {
        if self.error.is_none() {
            return self.queue.len();
        }
        self.queue
            .len()
            .saturating_sub(self.workers.saturating_sub(1))
    }

    /// `ModelChecker.printProgresStats(startTime, true)`: só no modo `-tool`, antes dos totais.
    /// A linha é `Progress(<nível>) at <hora>: N states generated (<x> s/min), ...` e o
    /// normalizador da régua a descarta (a taxa depende do relógio).
    fn print_progress_stats(&self) {
        let generated = self.total_generated();
        let distinct = self.fps.len();
        let queue = self.reporting_queue();
        let elapsed_ms = self.search_started.elapsed().as_millis().max(1) as f64;
        let factor = elapsed_ms / 60_000.0;
        let states_per_minute = (generated as f64 / factor) as u64;
        let distinct_per_minute = (distinct as f64 / factor) as u64;
        let text = format!(
            "Progress({}) at {}: {} states generated ({} s/min), {} distinct states found ({} ds/min), {} states left on queue.",
            self.depth_for_reporting(),
            tla_msg::clock::now(),
            grouped(generated),
            grouped(states_per_minute),
            grouped(distinct as u64),
            grouped(distinct_per_minute),
            grouped(queue as u64)
        );
        tla_msg::sink::print_message_text_with(
            ec::TLC_PROGRESS_STATS,
            &text,
            &[
                self.depth_for_reporting().to_string(),
                grouped(generated),
                grouped(states_per_minute),
                grouped(distinct as u64),
                grouped(distinct_per_minute),
                grouped(queue as u64),
            ],
        );
    }
}

/// `MP.format(n)`: os milhares com ponto, como o jar escreve as taxas.
fn grouped(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    out
}
