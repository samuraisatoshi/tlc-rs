//! O estado partilhado da busca com N threads: a fila e o trabalho em voo sob uma trava só, os
//! pedaços do conjunto de impressões digitais, o traço e os contadores (CD-TLARS-108).
//!
//! O laço de cada thread está em `parallel.rs`. Aqui ficam só as estruturas que as threads dividem
//! e as constantes que dizem como elas as dividem.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use tla_eval::action::Action;
use tla_eval::tool::Tool;

use crate::store::{AtomicFpShard, FingerprintSet, OutDegree, TraceLog};

use super::fault::Fault;
use super::Entry;

pub(super) fn flush_worker_lines(
    sender: &std::sync::mpsc::Sender<(tla_msg::sink::Stream, String)>,
) {
    for (stream, text) in tla_msg::sink::take_records() {
        let _ = sender.send((stream, text));
    }
}

/// A pilha de cada thread da busca: a mesma das expressões muito aninhadas da thread principal.
pub(super) const WORKER_STACK_BYTES: usize = 512 * 1024 * 1024;
/// Quantos estados uma thread tira da fila por vez: um lote corta as tomadas da trava da fila.
pub(super) const BATCH: usize = 32;
/// O maior conjunto que baixa a parede nesta máquina, medido de novo em 2026-12-04 sobre o código de
/// `main` (o teto anterior, 4, veio da branch `record/cd-108-pool`, que tinha outro código):
/// `MCLamportMutex`, 724 274 estados, três execuções por ponto.
///
/// | fios | parede mediana | CPU mediana |
/// |---|---|---|
/// | 4 | 6,72 s | 26,60 s |
/// | 8 | **5,74 s** | 44,87 s |
/// | 12 | 5,75 s | 56,91 s |
///
/// O joelho é 8, o número de núcleos de performance: 14,6% abaixo de 4 em parede. Doze não baixa
/// mais nada e gasta 27% mais CPU. O teto é decisão de medição, não de suposição.
pub(super) const MAX_USEFUL_THREADS: usize = 8;

/// Uma fila por thread de busca, alinhada a 128 bytes para evitar falso compartilhamento entre
/// núcleos, com o nível do primeiro elemento visível sem tomar a trava.
#[repr(align(128))]
pub(super) struct WorkerQueue {
    pub(super) queue: Mutex<VecDeque<Entry>>,
    pub(super) front_level: AtomicU32,
}

impl WorkerQueue {
    pub(super) fn new() -> WorkerQueue {
        WorkerQueue {
            queue: Mutex::new(VecDeque::new()),
            front_level: AtomicU32::new(u32::MAX),
        }
    }

    #[inline]
    fn refresh_front(q: &VecDeque<Entry>, front_level: &AtomicU32) {
        let lvl = q.front().map_or(u32::MAX, |e| e.level);
        front_level.store(lvl, Ordering::SeqCst);
    }
}

/// O estado da busca partilhado por todas as threads.
pub(super) struct Shared {
    pub(super) tool: Tool,
    pub(super) invariants: Arc<Vec<(Action, String)>>,
    pub(super) implied_actions: Arc<Vec<(Action, String)>>,
    pub(super) check_deadlock: bool,
    pub(super) seed: i64,
    /// A tabela de variáveis e o registro de valores de modelo da thread que construiu o
    /// avaliador: cada thread da busca ganha uma cópia, porque os dois são da thread.
    pub(super) variables: tla_eval::vars::Variables,
    pub(super) model: tla_value::model::Snapshot,
    /// As filas locais por worker (com roubo de trabalho da frente de menor nível).
    pub(super) queues: Vec<WorkerQueue>,
    pub(super) inflight: AtomicUsize,
    pub(super) waiting: AtomicUsize,
    pub(super) wait_lock: Mutex<()>,
    pub(super) available: std::sync::Condvar,
    /// Os fragmentos lock-free do conjunto de impressões digitais, particionados por `fp >> 58`.
    pub(super) fps: Vec<AtomicFpShard>,
    pub(super) finalize_next: AtomicUsize,
    /// O traço: a posição de cada estado escrito e o nível.
    pub(super) trace: Mutex<TraceLog>,
    /// `statesGenerated`: um contador por sucessor, de todas as threads.
    pub(super) generated: AtomicU64,
    /// `distinct`: os estados novos, para o `TLCGet("distinct")` de uma thread ver o total vivo.
    pub(super) distinct: AtomicU64,
    /// `size()` da fila, sem tomar a trava a cada consulta.
    pub(super) queue_len: AtomicUsize,
    /// `Worker.maxLevel`: o maior nível escrito.
    pub(super) max_level: AtomicU32,
    pub(super) outdegree: Mutex<OutDegree>,
    pub(super) coverage_fork: Option<tla_eval::coverage::Fork>,
    pub(super) coverage_merged: Mutex<Vec<tla_eval::coverage::Counts>>,
    pub(super) fault: Mutex<Option<Fault>>,
    /// A parada sem erro (`TLCSet("exit", TRUE)` ou um limite).
    pub(super) stop: AtomicBool,
    /// `-nowarning` da thread principal, copiado por cada thread da busca.
    pub(super) warnings: bool,
}

impl Shared {
    pub(super) fn fail(&self, fault: Fault) {
        let _guard = self.wait_lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut slot = self.fault.lock().unwrap_or_else(|e| e.into_inner());
        if slot.is_none() {
            *slot = Some(fault);
        }
        self.stop.store(true, Ordering::SeqCst);
        self.available.notify_all();
    }

    pub(super) fn finish_worker(
        &self,
        local: &OutDegree,
        sender: &std::sync::mpsc::Sender<(tla_msg::sink::Stream, String)>,
    ) {
        self.outdegree
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .merge(local);
        if let Some(counts) = tla_eval::coverage::take_counts() {
            self.coverage_merged
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(counts);
        }
        loop {
            let idx = self.finalize_next.fetch_add(1, Ordering::Relaxed);
            if idx >= self.fps.len() {
                break;
            }
            self.fps[idx].finalize();
        }
        tla_eval::modules::set_current_state(None);
        flush_worker_lines(sender);
        tla_eval::modules::remove_checker();
    }

    fn try_pop_from(&self, idx: usize, n: usize, max_lvl: u32) -> Vec<Entry> {
        let wq = &self.queues[idx];
        if wq.front_level.load(Ordering::Acquire) > max_lvl {
            return Vec::new();
        }
        let mut q = wq.queue.lock().unwrap_or_else(|e| e.into_inner());
        let Some(first) = q.front() else {
            wq.front_level.store(u32::MAX, Ordering::Release);
            return Vec::new();
        };
        if first.level > max_lvl {
            wq.front_level.store(first.level, Ordering::Release);
            return Vec::new();
        }
        let target_lvl = first.level;
        let limit = n.min(q.len());
        let mut taken = Vec::with_capacity(limit);
        while taken.len() < limit {
            match q.front() {
                Some(entry) if entry.level == target_lvl => {
                    taken.push(q.pop_front().expect("front conferido"));
                }
                _ => break,
            }
        }
        if !taken.is_empty() {
            self.inflight.fetch_add(taken.len(), Ordering::SeqCst);
            self.queue_len.fetch_sub(taken.len(), Ordering::Relaxed);
        }
        WorkerQueue::refresh_front(&q, &wq.front_level);
        drop(q);
        taken
    }

    /// Tira até `n` estados do menor nível disponível (priorizando a própria fila `worker_id` e
    /// roubando de outra quando ela tem nível menor ou quando a própria fila esvaziou).
    pub(super) fn take(&self, worker_id: usize, n: usize) -> Vec<Entry> {
        let count = self.queues.len();
        loop {
            if self.stop.load(Ordering::Acquire) {
                return Vec::new();
            }
            let mut min_lvl = u32::MAX;
            for wq in &self.queues {
                let lvl = wq.front_level.load(Ordering::Acquire);
                if lvl < min_lvl {
                    min_lvl = lvl;
                }
            }
            if min_lvl < u32::MAX {
                let taken = self.try_pop_from(worker_id, n, min_lvl);
                if !taken.is_empty() {
                    return taken;
                }
                for offset in 1..count {
                    let peer = (worker_id + offset) % count;
                    let mut stolen = self.try_pop_from(peer, n, min_lvl);
                    if !stolen.is_empty() {
                        for item in &mut stolen {
                            item.state = Arc::new(item.state.unshared_copy());
                        }
                        return stolen;
                    }
                }
            }
            let mut guard = self.wait_lock.lock().unwrap_or_else(|e| e.into_inner());
            if self.stop.load(Ordering::SeqCst) {
                return Vec::new();
            }
            self.waiting.fetch_add(1, Ordering::SeqCst);
            let any_ready = self
                .queues
                .iter()
                .any(|wq| wq.front_level.load(Ordering::SeqCst) < u32::MAX);
            if any_ready {
                self.waiting.fetch_sub(1, Ordering::SeqCst);
                continue;
            }
            if self.inflight.load(Ordering::SeqCst) == 0 {
                let late_ready = self
                    .queues
                    .iter()
                    .any(|wq| wq.front_level.load(Ordering::Acquire) < u32::MAX);
                if late_ready {
                    self.waiting.fetch_sub(1, Ordering::SeqCst);
                    continue;
                }
                self.waiting.fetch_sub(1, Ordering::SeqCst);
                self.stop.store(true, Ordering::SeqCst);
                self.available.notify_all();
                return Vec::new();
            }
            guard = self
                .available
                .wait(guard)
                .unwrap_or_else(|e| e.into_inner());
            self.waiting.fetch_sub(1, Ordering::SeqCst);
            drop(guard);
        }
    }

    /// O conjunto de impressões digitais: `true` quando o estado já era conhecido.
    #[inline]
    pub(super) fn put(&self, fingerprint: u64) -> bool {
        let shard = AtomicFpShard::shard_index(fingerprint);
        self.fps[shard].put(fingerprint)
    }

    /// Grava no traço os estados novos acumulados em `entries` (onde `item.loc` traz o `loc` do
    /// estado pai), descarta o último se falhou em invariante (`drop_last`), põe na fila local de
    /// `worker_id` e desconta `done` estados expandidos.
    pub(super) fn commit_batch(
        &self,
        worker_id: usize,
        mut entries: Vec<Entry>,
        done: usize,
        generated: u64,
        drop_last: bool,
    ) {
        if generated > 0 {
            self.generated.fetch_add(generated, Ordering::Relaxed);
        }
        if entries.is_empty() && done == 0 {
            return;
        }
        let unseen_total = entries.len();
        if unseen_total > 0 {
            self.distinct
                .fetch_add(unseen_total as u64, Ordering::Relaxed);
            let mut trace = self.trace.lock().unwrap_or_else(|e| e.into_inner());
            for item in &mut entries {
                item.loc = trace.write_successor(item.loc, item.fingerprint);
            }
            drop(trace);
            if drop_last {
                entries.pop();
            }
        }
        let count = entries.len();
        if count > 0 {
            let wq = &self.queues[worker_id];
            let mut q = wq.queue.lock().unwrap_or_else(|e| e.into_inner());
            let new_lvl = entries[0].level;
            if q.front().is_some_and(|front| new_lvl < front.level) {
                for item in entries.into_iter().rev() {
                    q.push_front(item);
                }
            } else {
                q.extend(entries);
            }
            WorkerQueue::refresh_front(&q, &wq.front_level);
            drop(q);
            self.queue_len.fetch_add(count, Ordering::Relaxed);
        }
        let prev_inflight = if done > 0 {
            self.inflight.fetch_sub(done, Ordering::SeqCst)
        } else {
            self.inflight.load(Ordering::SeqCst)
        };
        let now_zero = done > 0 && prev_inflight == done;
        if now_zero || (count > 0 && self.waiting.load(Ordering::SeqCst) > 0) {
            let _guard = self.wait_lock.lock().unwrap_or_else(|e| e.into_inner());
            self.available.notify_all();
        }
    }

    pub(super) fn requeue_unexpanded(&self, worker_id: usize, entries: Vec<Entry>) {
        let count = entries.len();
        if count == 0 {
            return;
        }
        let wq = &self.queues[worker_id];
        let mut q = wq.queue.lock().unwrap_or_else(|e| e.into_inner());
        for item in entries.into_iter().rev() {
            q.push_front(item);
        }
        WorkerQueue::refresh_front(&q, &wq.front_level);
        drop(q);
        self.queue_len.fetch_add(count, Ordering::Relaxed);
        let prev = self.inflight.fetch_sub(count, Ordering::SeqCst);
        if prev == count || self.waiting.load(Ordering::SeqCst) > 0 {
            let _guard = self.wait_lock.lock().unwrap_or_else(|e| e.into_inner());
            self.available.notify_all();
        }
    }

    /// Recolhe os estados que sobraram nas filas locais (quando a busca parou por erro ou limite).
    pub(super) fn drain_queues(&self) -> VecDeque<Entry> {
        let mut all = VecDeque::new();
        for wq in &self.queues {
            let mut q = wq.queue.lock().unwrap_or_else(|e| e.into_inner());
            all.extend(std::mem::take(&mut *q));
            wq.front_level.store(u32::MAX, Ordering::Release);
        }
        all
    }

    /// `TLCGet("diameter")`, `"distinct"` e `"queue"`: o que a thread da expansão vê do total.
    pub(super) fn publish(&self) {
        tla_eval::modules::publish_counts(tla_eval::modules::Counts {
            diameter: i64::from(self.max_level.load(Ordering::Relaxed)),
            distinct: self.distinct.load(Ordering::Relaxed) as i64,
            queue: self.queue_len.load(Ordering::Relaxed) as i64,
        });
    }

    pub(super) fn is_pause_stop(pause_req: bool) -> bool {
        pause_req
            || tla_msg::limits::state()
                .hit()
                .is_some_and(|h| h.kind == tla_msg::limits::Kind::Pause)
    }

    pub(super) fn tick_main(
        &self,
        initial_states: u64,
        threads: usize,
        progress: &mut super::summary::ProgressTracker,
    ) {
        self.publish_telemetry(initial_states, threads);
        let depth = self.max_level.load(Ordering::Relaxed).max(1);
        let gen = initial_states + self.generated.load(Ordering::Relaxed);
        let dist = self.distinct.load(Ordering::Relaxed);
        let queue = self.queue_len.load(Ordering::Relaxed) as u64;
        progress.maybe_report(depth, gen, dist, queue);
    }

    pub(super) fn publish_telemetry(&self, initial_states: u64, threads: usize) {
        let max_level = self.max_level.load(Ordering::Relaxed);
        let front_level = self
            .queues
            .iter()
            .map(|wq| wq.front_level.load(Ordering::Relaxed))
            .filter(|&lvl| lvl != u32::MAX)
            .min()
            .unwrap_or(max_level);
        let waiting = self.waiting.load(Ordering::Relaxed).min(threads);
        tla_msg::telemetry::state().publish(
            initial_states + self.generated.load(Ordering::Relaxed),
            self.distinct.load(Ordering::Relaxed),
            self.queue_len.load(Ordering::Relaxed) as u64,
            front_level,
            max_level,
            (threads - waiting) as u32,
            threads as u32,
        );
    }

    /// Reúne os 64 fragmentos já ordenados em paralelo pelas threads da busca.
    pub(super) fn merge_fps(&self) -> FingerprintSet {
        let mut shards = Vec::with_capacity(self.fps.len());
        let mut min_dist = i64::MAX;
        let mut total_len = 0usize;
        let mut prev_high: Option<(u64, u64)> = None;
        for shard in &self.fps {
            let (vec, shard_min) = shard.take_finalized();
            if shard_min < min_dist {
                min_dist = shard_min;
            }
            if let (Some(&first), Some(&last)) = (vec.first(), vec.last()) {
                let half = first >> 63;
                if let Some((p_half, p_last)) = prev_high {
                    if p_half == half {
                        let gap = (first - p_last) as i64;
                        if gap < min_dist {
                            min_dist = gap;
                        }
                    }
                }
                prev_high = Some((half, last));
            }
            total_len += vec.len();
            shards.push(vec);
        }
        FingerprintSet::from_sorted_shards(shards, min_dist, total_len)
    }
}
