use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use tla_eval::action::Action;

use crate::store::{AtomicFpShard, OutDegree, RamSlabBudget, SideTable, PARALLEL_FP_SHARDS};

use super::fault::{self, Fault};
use super::parallel_expand::expand;
use super::pool::{
    CachePadded, Shared, WorkerQueue, BATCH, MAX_USEFUL_THREADS, WORKER_STACK_BYTES,
};
use super::{Checker, Entry};

impl Checker {
    pub(super) fn search_parallel(&mut self) {
        let threads = self.pool.clamp(1, MAX_USEFUL_THREADS);
        let fps: Vec<AtomicFpShard> = (0..PARALLEL_FP_SHARDS)
            .map(|_| AtomicFpShard::new())
            .collect();
        let initial = std::mem::take(&mut self.fps).fingerprints();
        for fingerprint in &initial {
            let _ = fps[AtomicFpShard::shard_index(*fingerprint)].put(*fingerprint);
        }
        let initial_items = self.queue.take_all();
        let queue_len = initial_items.len();
        let slab_budget = RamSlabBudget::shared_from_env();
        let slab_side = SideTable::new();
        let queues: Vec<WorkerQueue> = (0..threads)
            .map(|_| WorkerQueue::new(Arc::clone(&slab_budget), Arc::clone(&slab_side)))
            .collect();
        for (i, mut item) in initial_items.into_iter().enumerate() {
            item.state = Arc::new(item.state.unshared_copy());
            let wq = &queues[i % threads];
            let mut q = wq.queue.lock().unwrap_or_else(|e| e.into_inner());
            let empty_before = q.is_empty();
            let item_lvl = item.level;
            q.enqueue(item.into_raw());
            if empty_before {
                wq.front_level.store(item_lvl, Ordering::Release);
            }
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
            slab_budget,
            slab_side,
            inflight: CachePadded(AtomicUsize::new(0)),
            waiting: CachePadded(AtomicUsize::new(0)),
            wait_lock: Mutex::new(()),
            available: std::sync::Condvar::new(),
            fps,
            trace: std::mem::take(&mut self.trace),
            generated: CachePadded(AtomicU64::new(0)),
            distinct: CachePadded(AtomicU64::new(initial.len() as u64)),
            queue_len: CachePadded(AtomicUsize::new(queue_len)),
            max_level: CachePadded(AtomicU32::new(0)),
            outdegree: Mutex::new(OutDegree::new()),
            fault: Mutex::new(None),
            stop: AtomicBool::new(false),
            warnings: self.warnings,
        });
        if std::env::var_os("TLARS_LOCK_STATS").is_some() {
            tla_value::spin::reset_contended();
        }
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
        let mut progress =
            super::summary::ProgressTracker::new(self.initial_states, initial.len() as u64);
        let mut ticks = 0u32;
        let mut msg_ticks = 0u32;
        loop {
            match receiver.recv_timeout(std::time::Duration::from_millis(1)) {
                Ok((stream, text)) => {
                    tla_msg::sink::push_record(stream, &text);
                    msg_ticks = msg_ticks.wrapping_add(1);
                    if msg_ticks.is_multiple_of(256) {
                        shared.tick_main(self.initial_states, threads, &mut progress);
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    ticks = ticks.wrapping_add(1);
                    if ticks.is_multiple_of(50) {
                        shared.tick_main(self.initial_states, threads, &mut progress);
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
        let fault = Shared::adopt_into_checker(shared, self, threads);
        self.publish();
        if let Some(fault) = fault {
            fault::replay(self, fault);
        }
    }
}

fn worker(
    worker_id: usize,
    shared: &Shared,
    sender: &std::sync::mpsc::Sender<(tla_msg::sink::Stream, String)>,
) {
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
    let mut prev_state: Option<Arc<tla_eval::state::StateMut>> = None;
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
            let _ = prev_state.replace(Arc::clone(&entry.state));
            let (pending, added, drop_last_pending, aborted) = expand(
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
            flush_lines(sender);
            let pause_req = tla_msg::telemetry::state().pause_requested();
            if shared.stop.load(Ordering::Acquire) || pause_req {
                if pause_req {
                    tla_msg::limits::state().trip(tla_msg::limits::Kind::Pause, 0, 0);
                    shared.fail(Fault::Limit);
                }
                let is_pause = Shared::is_pause_stop(pause_req);
                let mut leftover: Vec<Entry> = Vec::new();
                if is_pause {
                    if let Some(unexpanded) = aborted {
                        done_since_commit -= 1;
                        leftover.push(unexpanded);
                    }
                }
                leftover.extend(rest);
                let extra_done = if is_pause { 0 } else { leftover.len() };
                shared.commit_batch(
                    worker_id,
                    local_pending,
                    done_since_commit + extra_done,
                    generated_since_commit,
                    drop_last_pending,
                );
                if is_pause {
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
    tla_eval::modules::set_current_state(None);
    flush_lines(sender);
    tla_eval::modules::remove_checker();
}

fn flush_lines(sender: &std::sync::mpsc::Sender<(tla_msg::sink::Stream, String)>) {
    for (stream, text) in tla_msg::sink::take_records() {
        let _ = sender.send((stream, text));
    }
}
