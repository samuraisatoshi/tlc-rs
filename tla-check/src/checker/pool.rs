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

use crate::store::{FingerprintSet, OutDegree, TraceLog};

use super::fault::Fault;
use super::Entry;

/// A pilha de cada thread da busca: a mesma das expressões muito aninhadas da thread principal.
pub(super) const WORKER_STACK_BYTES: usize = 512 * 1024 * 1024;
/// Quantos estados uma thread tira da fila por vez: um lote corta as tomadas da trava da fila.
pub(super) const BATCH: usize = 32;
/// Quantos pedaços o conjunto de impressões digitais tem por thread: mais pedaços que threads, para
/// dois estados quentes não disputarem a mesma trava.
pub(super) const SHARDS_PER_THREAD: usize = 4;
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

/// A fila e o trabalho em voo, sob uma trava só: quem acha a fila vazia com nada em voo encerra a
/// busca; quem acha a fila vazia com trabalho em voo espera no `Condvar` até chegar estado novo ou
/// até o último estado em voo terminar. Uma thread que espera não queima CPU.
pub(super) struct Work {
    pub(super) queue: VecDeque<Entry>,
    /// Os estados tirados da fila e ainda não terminados de expandir.
    pub(super) inflight: usize,
    /// A busca acabou (a fila esvaziou com tudo terminado).
    pub(super) closed: bool,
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
    /// A fila, o trabalho em voo e o aviso de que há estado novo.
    pub(super) work: Mutex<Work>,
    pub(super) available: std::sync::Condvar,
    /// Os pedaços do conjunto de impressões digitais (`SHARDS_PER_THREAD` por thread).
    pub(super) fps: Vec<Mutex<FingerprintSet>>,
    pub(super) fps_mask: u64,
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
    /// O grau de saída, por thread, junto no fim.
    pub(super) outdegree: Mutex<OutDegree>,
    /// Um erro achado: o primeiro vale e para todas as threads.
    pub(super) fault: Mutex<Option<Fault>>,
    /// A parada sem erro (`TLCSet("exit", TRUE)` ou um limite).
    pub(super) stop: AtomicBool,
    /// `-nowarning` da thread principal, copiado por cada thread da busca.
    pub(super) warnings: bool,
}

impl Shared {
    pub(super) fn fail(&self, fault: Fault) {
        // A ordem importa: `stop` e o aviso saem com a trava da fila na mão. Sem ela, um fio que já
        // conferiu `stop` e ainda não chamou `wait` perde o aviso e dorme para sempre (CD-TLARS-128).
        let mut work = self.work.lock().unwrap_or_else(|e| e.into_inner());
        let mut slot = self.fault.lock().unwrap_or_else(|e| e.into_inner());
        if slot.is_none() {
            *slot = Some(fault);
        }
        self.stop.store(true, Ordering::Release);
        work.closed = true;
        self.available.notify_all();
    }

    /// Tira até `n` estados da fila e conta cada um como em voo. Com a fila vazia e trabalho em voo,
    /// espera no `Condvar` (a thread dorme, não gira); com a fila vazia e nada em voo, encerra.
    pub(super) fn take(&self, n: usize) -> Vec<Entry> {
        let mut work = self.work.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if self.stop.load(Ordering::Acquire) {
                return Vec::new();
            }
            if !work.queue.is_empty() {
                let mut taken = Vec::with_capacity(n.min(work.queue.len()));
                while taken.len() < n {
                    match work.queue.pop_front() {
                        Some(entry) => taken.push(entry),
                        None => break,
                    }
                }
                work.inflight += taken.len();
                self.queue_len.fetch_sub(taken.len(), Ordering::Relaxed);
                return taken;
            }
            if work.inflight == 0 {
                work.closed = true;
                self.available.notify_all();
                return Vec::new();
            }
            work = self.available.wait(work).unwrap_or_else(|e| e.into_inner());
        }
    }

    /// Termina `remaining` estados em voo. O último avisa quem espera que a busca pode ter acabado.
    pub(super) fn finish(&self, remaining: usize) {
        if remaining == 0 {
            return;
        }
        let mut work = self.work.lock().unwrap_or_else(|e| e.into_inner());
        work.inflight -= remaining;
        if work.inflight == 0 {
            self.available.notify_all();
        }
    }

    /// O conjunto de impressões digitais: `true` quando o estado já era conhecido.
    pub(super) fn put(&self, fingerprint: u64) -> bool {
        let shard = (fingerprint & self.fps_mask) as usize;
        let seen = self.fps[shard]
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .put(fingerprint);
        if !seen {
            self.distinct.fetch_add(1, Ordering::Relaxed);
        }
        seen
    }

    /// Põe na fila, numa tomada de trava só, os sucessores novos de um estado.
    pub(super) fn enqueue_all(&self, entries: Vec<Entry>) {
        if entries.is_empty() {
            return;
        }
        let count = entries.len();
        let mut work = self.work.lock().unwrap_or_else(|e| e.into_inner());
        work.queue.extend(entries);
        // O contador sobe com a trava na mão: `take` subtrai com ela, e subir depois podia fazer a
        // conta passar por baixo de zero (CD-TLARS-128).
        self.queue_len.fetch_add(count, Ordering::Relaxed);
        drop(work);
        // Um aviso basta: quem acorda tira um lote de até BATCH estados. `notify_all` acordava os
        // oito fios para um só pegar o trabalho (CD-TLARS-128).
        self.available.notify_one();
    }

    /// `TLCGet("diameter")`, `"distinct"` e `"queue"`: o que a thread da expansão vê do total.
    pub(super) fn publish(&self) {
        tla_eval::modules::publish_counts(tla_eval::modules::Counts {
            diameter: i64::from(self.max_level.load(Ordering::Relaxed)),
            distinct: self.distinct.load(Ordering::Relaxed) as i64,
            queue: self.queue_len.load(Ordering::Relaxed) as i64,
        });
    }

    /// Esvazia os pedaços num conjunto só, para os totais e a mensagem de sucesso.
    pub(super) fn merge_fps(&self) -> FingerprintSet {
        let mut merged = FingerprintSet::new();
        for shard in &self.fps {
            let taken = std::mem::take(&mut *shard.lock().unwrap_or_else(|e| e.into_inner()));
            for fingerprint in taken.fingerprints() {
                let _ = merged.put(fingerprint);
            }
        }
        merged
    }
}
