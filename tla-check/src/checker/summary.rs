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

        report::depth(if self.total_generated() == 0 {
            0
        } else {
            self.depth_for_reporting()
        });
        if success {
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

    fn print_progress_stats(&self) {
        let generated = self.total_generated();
        let distinct = self.fps.len() as u64;
        let queue = self.reporting_queue() as u64;
        let elapsed_ms = self.search_started.elapsed().as_millis().max(1) as f64;
        let factor = elapsed_ms / 60_000.0;
        let states_per_minute = (generated as f64 / factor) as u64;
        let distinct_per_minute = (distinct as f64 / factor) as u64;
        emit_progress_stats(
            self.depth_for_reporting(),
            generated,
            states_per_minute,
            distinct,
            distinct_per_minute,
            queue,
        );
    }
}

pub(super) fn emit_progress_stats(
    depth: u32,
    generated: u64,
    states_per_minute: u64,
    distinct: u64,
    distinct_per_minute: u64,
    queue: u64,
) {
    let text = format!(
        "Progress({}) at {}: {} states generated ({} s/min), {} distinct states found ({} ds/min), {} states left on queue.",
        depth,
        tla_msg::clock::now(),
        grouped(generated),
        grouped(states_per_minute),
        grouped(distinct),
        grouped(distinct_per_minute),
        grouped(queue)
    );
    tla_msg::sink::print_message_text_with(
        ec::TLC_PROGRESS_STATS,
        &text,
        &[
            depth.to_string(),
            grouped(generated),
            grouped(states_per_minute),
            grouped(distinct),
            grouped(distinct_per_minute),
            grouped(queue),
        ],
    );
}

pub(super) struct ProgressTracker {
    prev_at: std::time::Instant,
    next_due: std::time::Instant,
    prev_generated: u64,
    prev_distinct: u64,
}

impl ProgressTracker {
    pub(super) fn new(initial_generated: u64, initial_distinct: u64) -> ProgressTracker {
        let now = std::time::Instant::now();
        ProgressTracker {
            prev_at: now,
            next_due: now + std::time::Duration::from_secs(3),
            prev_generated: initial_generated,
            prev_distinct: initial_distinct,
        }
    }

    pub(super) fn maybe_report(&mut self, depth: u32, generated: u64, distinct: u64, queue: u64) {
        let now = std::time::Instant::now();
        if now < self.next_due {
            return;
        }
        let dt_ms = now.duration_since(self.prev_at).as_millis().max(1) as f64;
        let factor = dt_ms / 60_000.0;
        let s_min = (generated.saturating_sub(self.prev_generated) as f64 / factor) as u64;
        let ds_min = (distinct.saturating_sub(self.prev_distinct) as f64 / factor) as u64;
        emit_progress_stats(depth, generated, s_min, distinct, ds_min, queue);
        self.prev_at = now;
        self.next_due = now + std::time::Duration::from_secs(60);
        self.prev_generated = generated;
        self.prev_distinct = distinct;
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
