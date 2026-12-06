//! A busca em largura com N threads: uma fila e um conjunto de impressões digitais partilhados, e
//! uma contagem de trabalho em voo que só deixa uma thread sair quando não há mais nada a fazer.
//!
//! O trabalho de uma thread é o mesmo do `Worker` de um thread só: tira estados da fila, gera os
//! sucessores, guarda os novos e checa as invariantes e as propriedades de ação. O primeiro erro
//! vira uma `Fault` e para todas as threads; a thread principal refaz a mensagem e o traço com o
//! código de um thread só, então a saída de uma falha não muda. Com `-workers 1` o caminho
//! sequencial de `worker.rs` continua sendo o único usado, byte a byte igual ao v0.1.17.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use tla_eval::action::Action;
use tla_eval::state::{State, StateMut};
use tla_eval::tool::NextStateFunctor;
use tla_msg::ec;
use tla_value::error::{catch_throwable, VResult, ValueError};

use crate::store::{AtomicFpShard, OutDegree, StateQueue, PARALLEL_FP_SHARDS};

use super::fault::{self, Fault};
use super::pool::{Shared, WorkerQueue, BATCH, MAX_USEFUL_THREADS, WORKER_STACK_BYTES};
use super::thrown;
use super::{Checker, Entry};

impl Checker {
    /// A busca com N threads. Devolve quando todas terminaram e adota os resultados no `Checker`,
    /// para o resumo e o relato de erro continuarem sendo os de `worker.rs`.
    pub(super) fn search_parallel(&mut self) {
        let threads = self.pool.clamp(1, MAX_USEFUL_THREADS);
        // As impressões digitais dos estados iniciais já estão no conjunto; os fragmentos começam
        // com elas, senão um estado inicial seria contado e expandido outra vez como sucessor.
        let fps: Vec<AtomicFpShard> = (0..PARALLEL_FP_SHARDS)
            .map(|_| AtomicFpShard::new())
            .collect();
        let initial = std::mem::take(&mut self.fps).fingerprints();
        for fingerprint in &initial {
            let _ = fps[AtomicFpShard::shard_index(*fingerprint)].put(*fingerprint);
        }
        let initial_items = self.queue.take_all();
        let queue_len = initial_items.len();
        let queues: Vec<WorkerQueue> = (0..threads).map(|_| WorkerQueue::new()).collect();
        for (i, mut item) in initial_items.into_iter().enumerate() {
            item.state = Arc::new(item.state.unshared_copy());
            let wq = &queues[i % threads];
            let mut q = wq.queue.lock().unwrap_or_else(|e| e.into_inner());
            if q.is_empty() {
                wq.front_level.store(item.level, Ordering::Release);
            }
            q.push_back(item);
        }
        let shared = Arc::new(Shared {
            tool: Arc::clone(&self.tool),
            invariants: Arc::clone(&self.invariants),
            implied_actions: Arc::clone(&self.implied_actions),
            check_deadlock: self.check_deadlock,
            seed: self.seed,
            variables: tla_eval::vars::snapshot(),
            model: tla_value::model::snapshot(),
            queues,
            inflight: AtomicUsize::new(0),
            waiting: AtomicUsize::new(0),
            wait_lock: Mutex::new(()),
            available: std::sync::Condvar::new(),
            fps,
            finalize_next: AtomicUsize::new(0),
            trace: Mutex::new(std::mem::take(&mut self.trace)),
            generated: AtomicU64::new(0),
            distinct: AtomicU64::new(initial.len() as u64),
            queue_len: AtomicUsize::new(queue_len),
            max_level: AtomicU32::new(0),
            outdegree: Mutex::new(OutDegree::new()),
            fault: Mutex::new(None),
            stop: AtomicBool::new(false),
            warnings: self.warnings,
        });
        // Os estados iniciais já estão na fila e no traço; as threads só expandem.
        if std::env::var_os("TLARS_LOCK_STATS").is_some() {
            tla_value::spin::reset_contended();
        }
        // O que as threads escrevem (o `TLC.Print` da expansão) vai por um canal para a thread
        // principal: só ela tem o eco, o histórico e os limites da saída. Quem escreve não guarda
        // a linha, então uma busca sem fim não cresce em memória e o limite de disco vê o texto.
        let (sender, receiver) = std::sync::mpsc::channel();
        let mut handles = Vec::with_capacity(threads);
        for index in 0..threads {
            let shared = Arc::clone(&shared);
            let sender = sender.clone();
            let handle = std::thread::Builder::new()
                .name(format!("tla-worker-{index}"))
                .stack_size(WORKER_STACK_BYTES)
                .spawn(move || worker(index, &shared, &sender))
                .expect("criar a thread da busca");
            handles.push(handle);
        }
        drop(sender);
        // Repassa as linhas enquanto as threads trabalham; depois de todas terminarem, o canal
        // fecha e o resto sai no laço.
        let mut ticks = 0u32;
        let mut msg_ticks = 0u32;
        loop {
            match receiver.recv_timeout(std::time::Duration::from_millis(1)) {
                Ok((stream, text)) => {
                    tla_msg::sink::push_record(stream, &text);
                    msg_ticks = msg_ticks.wrapping_add(1);
                    if msg_ticks.is_multiple_of(256) {
                        shared.publish_telemetry(self.initial_states, threads);
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    ticks = ticks.wrapping_add(1);
                    if ticks.is_multiple_of(50) {
                        shared.publish_telemetry(self.initial_states, threads);
                    }
                    if handles.iter().all(|handle| handle.is_finished()) {
                        break;
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
        for (stream, text) in receiver.try_iter() {
            tla_msg::sink::push_record(stream, &text);
        }
        for handle in handles {
            if let Err(payload) = handle.join() {
                std::panic::resume_unwind(payload);
            }
        }
        if std::env::var_os("TLARS_LOCK_STATS").is_some() {
            eprintln!(
                "tlc-rs lock stats: workers={threads} spin_waits={}",
                tla_value::spin::contended()
            );
        }
        // Adota os resultados: sem thread viva, as travas são só do que sobrou.
        self.queue = StateQueue::from_items(shared.drain_queues());
        self.trace = std::mem::take(&mut *shared.trace.lock().unwrap_or_else(|e| e.into_inner()));
        self.fps = shared.merge_fps();
        self.generated = shared.generated.load(Ordering::Acquire);
        self.run_max_level = shared.max_level.load(Ordering::Acquire);
        self.outdegree =
            std::mem::take(&mut *shared.outdegree.lock().unwrap_or_else(|e| e.into_inner()));
        let fault = shared
            .fault
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        self.publish();
        if let Some(fault) = fault {
            fault::replay(self, fault);
        }
    }
}

/// O laço de uma thread: tira estados em lotes e expande cada um até a fila esvaziar (e nada estar
/// em voo) ou a busca parar.
fn worker(
    worker_id: usize,
    shared: &Shared,
    sender: &std::sync::mpsc::Sender<(tla_msg::sink::Stream, String)>,
) {
    // O avaliador guarda na thread a tabela de variáveis, o registro de valores de modelo e a
    // função de impressão digital; a thread nova parte das mesmas.
    tla_eval::vars::install(shared.variables.clone());
    tla_value::model::install(shared.model.clone());
    let tool = shared.tool.worker_copy();
    let invariants: Vec<(Action, String)> = shared
        .invariants
        .iter()
        .map(|(act, name)| (act.unshared_copy(), name.clone()))
        .collect();
    let implied_actions: Vec<(Action, String)> = shared
        .implied_actions
        .iter()
        .map(|(act, name)| (act.unshared_copy(), name.clone()))
        .collect();
    tla_eval::modules::set_fp64(Arc::clone(&tool.fp64));
    tla_msg::sink::set_warnings(shared.warnings);
    tla_eval::modules::install_checker();
    tla_eval::modules::set_random_seed(shared.seed);
    tla_eval::modules::set_random_worker(true);
    let mut local = OutDegree::new();
    'search: loop {
        if shared.stop.load(Ordering::Acquire) {
            break;
        }
        if tla_msg::limits::stopped() || tla_msg::telemetry::state().pause_requested() {
            if tla_msg::telemetry::state().pause_requested() {
                tla_msg::limits::state().trip(tla_msg::limits::Kind::Pause, 0, 0);
            }
            shared.fail(Fault::Limit);
            break;
        }
        let batch = shared.take(worker_id, BATCH);
        if batch.is_empty() {
            break;
        }
        let mut rest = batch.into_iter();
        let mut local_pending = Vec::new();
        let mut done_since_commit = 0usize;
        let mut generated_since_commit = 0u64;
        while let Some(entry) = rest.next() {
            let (pending, added, drop_last_pending) = expand(
                shared,
                &tool,
                &invariants,
                &implied_actions,
                entry,
                &mut local,
            );
            done_since_commit += 1;
            generated_since_commit += added as u64;
            local_pending.extend(pending);
            // O `TLC.Print` do estado sai agora: a thread principal o repassa na hora.
            flush_lines(sender);
            if shared.stop.load(Ordering::Acquire) || tla_msg::telemetry::state().pause_requested()
            {
                if tla_msg::telemetry::state().pause_requested() {
                    tla_msg::limits::state().trip(tla_msg::limits::Kind::Pause, 0, 0);
                    shared.fail(Fault::Limit);
                }
                let leftover: Vec<Entry> = rest.collect();
                let extra_done = if tla_msg::telemetry::state().pause_requested() {
                    0
                } else {
                    leftover.len()
                };
                shared.commit_batch(
                    worker_id,
                    local_pending,
                    done_since_commit + extra_done,
                    generated_since_commit,
                    drop_last_pending,
                );
                if tla_msg::telemetry::state().pause_requested() {
                    shared.requeue_unexpanded(worker_id, leftover);
                }
                break 'search;
            }
            if tla_eval::modules::stop_requested() {
                let _guard = shared.wait_lock.lock().unwrap_or_else(|e| e.into_inner());
                shared.stop.store(true, Ordering::SeqCst);
                shared.available.notify_all();
                drop(_guard);
                shared.commit_batch(
                    worker_id,
                    local_pending,
                    done_since_commit + rest.len(),
                    generated_since_commit,
                    drop_last_pending,
                );
                break 'search;
            }
            let remaining = rest.len();
            if remaining == 0
                || drop_last_pending
                || local_pending.len() >= BATCH
                || (!local_pending.is_empty()
                    && (shared.waiting.load(Ordering::Relaxed) > 0
                        || shared.queue_len.load(Ordering::Relaxed) < 256))
            {
                shared.commit_batch(
                    worker_id,
                    std::mem::take(&mut local_pending),
                    done_since_commit,
                    generated_since_commit,
                    drop_last_pending,
                );
                done_since_commit = 0;
                generated_since_commit = 0;
            }
        }
    }
    shared
        .outdegree
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .merge(&local);
    loop {
        let idx = shared.finalize_next.fetch_add(1, Ordering::Relaxed);
        if idx >= shared.fps.len() {
            break;
        }
        shared.fps[idx].finalize();
    }
    tla_eval::modules::set_current_state(None);
    flush_lines(sender);
    tla_eval::modules::remove_checker();
}

/// Manda à thread principal o que esta thread escreveu desde a última vez.
fn flush_lines(sender: &std::sync::mpsc::Sender<(tla_msg::sink::Stream, String)>) {
    for (stream, text) in tla_msg::sink::take_records() {
        let _ = sender.send((stream, text));
    }
}

/// Expande o estado: a mesma ordem de `Worker.addElement`, com o erro guardado em vez de impresso.
fn expand(
    shared: &Shared,
    tool: &tla_eval::tool::Tool,
    invariants: &[(Action, String)],
    implied_actions: &[(Action, String)],
    entry: Entry,
    local: &mut OutDegree,
) -> (Vec<Entry>, usize, bool) {
    tla_eval::modules::set_current_state(Some((
        Arc::as_ptr(&entry.state) as usize,
        entry.fingerprint,
        entry.level,
    )));
    // O `TLCGet` da expansão vê os totais vivos, como no `Worker` de um thread.
    shared.publish();
    let state = State::Mut(Arc::clone(&entry.state));
    let mut adapter = Adapter {
        shared,
        tool,
        invariants,
        implied_actions,
        current: entry.clone(),
        unseen: 0,
        added: 0,
        failed: false,
        drop_last_pending: false,
        pending: Vec::new(),
    };
    let outcome = catch_throwable(|| tool.get_next_states(&mut adapter, &state));
    let added = adapter.added;
    let unseen = adapter.unseen;
    let failed = adapter.failed;
    let drop_last_pending = adapter.drop_last_pending;
    let pending = std::mem::take(&mut adapter.pending);
    drop(adapter);
    match outcome {
        Ok(()) => {
            local.add_sample(unseen);
            if shared.check_deadlock && added == 0 {
                // Um estado sem sucessor algum, dentro do modelo ou não.
                shared.fail(Fault::Violation {
                    current: entry,
                    successor: None,
                    code: ec::TLC_DEADLOCK_REACHED,
                    parameter: None,
                });
            }
        }
        Err(error) => {
            if !failed {
                fault::record_thrown(shared, &entry, error);
            }
        }
    }
    (pending, added, drop_last_pending)
}

/// `Worker` como quem recebe cada sucessor, escrevendo no estado partilhado.
struct Adapter<'a> {
    shared: &'a Shared,
    tool: &'a tla_eval::tool::Tool,
    invariants: &'a [(Action, String)],
    implied_actions: &'a [(Action, String)],
    current: Entry,
    /// Os sucessores novos deste estado, para o grau de saída.
    unseen: usize,
    /// Todos os sucessores gerados deste estado (o deadlock é o zero).
    added: usize,
    /// Uma `Fault` já foi guardada: o erro que sobe daqui não se classifica de novo.
    failed: bool,
    /// O último sucessor novo falhou na invariante ou propriedade: entra no traço, mas não na fila.
    drop_last_pending: bool,
    /// Os sucessores novos deste estado, que entram na fila numa tomada de trava só.
    pending: Vec<Entry>,
}

impl NextStateFunctor for Adapter<'_> {
    fn add_next(
        &mut self,
        current: &State,
        action: &Action,
        successor: Arc<StateMut>,
    ) -> VResult<()> {
        self.added += 1;
        match catch_throwable(|| self.process(current, action, &successor)) {
            Ok(()) => Ok(()),
            Err(error) => {
                if !self.failed {
                    self.failed = true;
                    fault::record_thrown(self.shared, &self.current, error);
                }
                Err(ValueError::stop())
            }
        }
    }
}

impl Adapter<'_> {
    /// O corpo do `try` de `addElement`.
    fn process(
        &mut self,
        current: &State,
        action: &Action,
        successor: &Arc<StateMut>,
    ) -> VResult<()> {
        let tool = self.tool;
        let succ_state = State::Mut(Arc::clone(successor));
        if !tool.is_good_state(&succ_state) {
            self.failed = true;
            self.shared.fail(Fault::Incomplete {
                current: self.current.clone(),
                successor: Arc::clone(successor),
                action: action.clone(),
            });
            return Err(ValueError::stop());
        }
        let in_model =
            tool.is_in_model(&succ_state)? && tool.is_in_actions(current, &succ_state)?;
        let mut unseen = true;
        if in_model {
            let fingerprint = tool.state_fingerprint(successor)?;
            let seen = self.shared.put(fingerprint);
            if !seen {
                let next_level = self.current.level.saturating_add(1);
                if self.unseen == 0 && next_level > self.shared.max_level.load(Ordering::Relaxed) {
                    self.shared
                        .max_level
                        .fetch_max(next_level, Ordering::Relaxed);
                }
                self.unseen += 1;
                self.pending.push(Entry {
                    state: Arc::clone(successor),
                    loc: self.current.loc,
                    fingerprint,
                    level: next_level,
                });
            }
            unseen = !seen;
        }
        if unseen {
            match self.check_invariants(&succ_state, successor) {
                Ok(false) => {}
                Ok(true) => {
                    self.drop_last_pending = true;
                    return Err(ValueError::stop());
                }
                Err(err) => {
                    self.drop_last_pending = true;
                    return Err(err);
                }
            }
        }
        match self.check_implied(current, &succ_state, successor) {
            Ok(false) => Ok(()),
            Ok(true) => {
                if in_model && unseen {
                    self.drop_last_pending = true;
                }
                Err(ValueError::stop())
            }
            Err(err) => {
                if in_model && unseen {
                    self.drop_last_pending = true;
                }
                Err(err)
            }
        }
    }

    /// `doNextCheckInvariants`: `true` se alguma invariante falhou ou não pôde ser avaliada.
    fn check_invariants(&mut self, succ_state: &State, successor: &Arc<StateMut>) -> VResult<bool> {
        let tool = self.tool;
        for (action, name) in self.invariants.iter() {
            match catch_throwable(|| tool.is_valid_in(action, succ_state)) {
                Ok(true) => {}
                Ok(false) => {
                    self.failed = true;
                    self.shared.fail(Fault::Violation {
                        current: self.current.clone(),
                        successor: Some(Arc::clone(successor)),
                        code: ec::TLC_INVARIANT_VIOLATED_BEHAVIOR,
                        parameter: Some(name.clone()),
                    });
                    return Ok(true);
                }
                Err(error) if thrown::is_limit(&error) => {
                    self.failed = true;
                    self.shared.fail(Fault::Limit);
                    return Err(ValueError::limit());
                }
                Err(error) => {
                    self.failed = true;
                    self.shared.fail(Fault::EvalFailed {
                        current: self.current.clone(),
                        successor: Arc::clone(successor),
                        code: ec::TLC_INVARIANT_EVALUATION_FAILED,
                        name: name.clone(),
                        error,
                    });
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// `doNextCheckImplied`: `true` se alguma propriedade de ação falhou.
    fn check_implied(
        &mut self,
        current_state: &State,
        succ_state: &State,
        successor: &Arc<StateMut>,
    ) -> VResult<bool> {
        let tool = self.tool;
        for (action, name) in self.implied_actions.iter() {
            match catch_throwable(|| tool.is_valid(action, current_state, succ_state)) {
                Ok(true) => {}
                Ok(false) => {
                    self.failed = true;
                    self.shared.fail(Fault::Violation {
                        current: self.current.clone(),
                        successor: Some(Arc::clone(successor)),
                        code: ec::TLC_ACTION_PROPERTY_VIOLATED_BEHAVIOR,
                        parameter: Some(name.clone()),
                    });
                    return Ok(true);
                }
                Err(error) if thrown::is_limit(&error) => {
                    self.failed = true;
                    self.shared.fail(Fault::Limit);
                    return Err(ValueError::limit());
                }
                Err(error) => {
                    self.failed = true;
                    self.shared.fail(Fault::EvalFailed {
                        current: self.current.clone(),
                        successor: Arc::clone(successor),
                        code: ec::TLC_ACTION_PROPERTY_EVALUATION_FAILED,
                        name: name.clone(),
                        error,
                    });
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}
