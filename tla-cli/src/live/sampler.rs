use std::collections::VecDeque;
use std::fmt::Write as _;

use tla_msg::limits::Settings;
use tla_msg::telemetry::{Control, Snapshot, Stage};

use crate::llm::parse::clean_field;

const MAX_SAMPLES: usize = 128;
const WINDOW_MS: u128 = 5_000;

#[derive(Clone, Copy)]
struct Point {
    elapsed_ms: u128,
    generated: u64,
    distinct: u64,
    queue: u64,
}

pub struct Sampler {
    spec: String,
    run_id: String,
    limits: Settings,
    history: VecDeque<Point>,
    last_stage: Stage,
    stage_started_ms: u128,
    unbounded_streak: u32,
}

pub struct LiveMetrics {
    pub what_code: &'static str,
    pub signal: &'static str,
    pub decision: &'static str,
    pub what_text: &'static str,
    pub why_text: String,
    pub spec: String,
    pub stage: &'static str,
    pub front_level: u32,
    pub max_level: u32,
    pub run_id: String,
    pub elapsed_s: u64,
    pub stage_s: u64,
    pub ram_eta_s: Option<u64>,
    pub queue_eta_s: Option<u64>,
    pub time_left_s: Option<u64>,
    pub workers_busy: u32,
    pub workers_total: u32,
    pub generated: u64,
    pub distinct: u64,
    pub states_s: u64,
    pub queue: u64,
    pub d_queue_s: i64,
    pub novelty_pct: u64,
    pub ram_mib: u64,
    pub ram_cap_mib: Option<u64>,
    pub b_per_state: u64,
}

impl Sampler {
    pub fn new(spec: String, run_id: String, limits: Settings) -> Self {
        Self {
            spec,
            run_id,
            limits,
            history: VecDeque::with_capacity(MAX_SAMPLES),
            last_stage: Stage::Idle,
            stage_started_ms: 0,
            unbounded_streak: 0,
        }
    }

    pub fn observe(&mut self, elapsed_ms: u128, snap: Snapshot, ram_bytes: u64) -> LiveMetrics {
        if snap.stage != self.last_stage {
            self.last_stage = snap.stage;
            self.stage_started_ms = elapsed_ms;
        }
        let now = Point {
            elapsed_ms,
            generated: snap.generated,
            distinct: snap.distinct,
            queue: snap.queue,
        };
        if self.history.len() == MAX_SAMPLES {
            self.history.pop_front();
        }
        self.history.push_back(now);

        let anchor = self
            .history
            .iter()
            .rev()
            .find(|p| elapsed_ms.saturating_sub(p.elapsed_ms) >= WINDOW_MS)
            .or_else(|| self.history.front())
            .copied()
            .unwrap_or(now);

        let dt_ms = elapsed_ms.saturating_sub(anchor.elapsed_ms).max(1);
        let d_gen = now.generated.saturating_sub(anchor.generated);
        let d_dist = now.distinct.saturating_sub(anchor.distinct);
        let states_s = if elapsed_ms == anchor.elapsed_ms {
            0
        } else {
            ((d_gen as u128 * 1_000) / dt_ms) as u64
        };
        let dist_s = if elapsed_ms == anchor.elapsed_ms {
            0
        } else {
            ((d_dist as u128 * 1_000) / dt_ms) as u64
        };
        let d_queue_s = if elapsed_ms == anchor.elapsed_ms {
            0
        } else {
            let dq = now.queue as i128 - anchor.queue as i128;
            ((dq * 1_000) / dt_ms as i128) as i64
        };
        let novelty_pct = match d_dist.saturating_mul(100).checked_div(d_gen) {
            Some(pct) => pct,
            None => now
                .distinct
                .saturating_mul(100)
                .checked_div(now.generated)
                .unwrap_or(0),
        };
        let b_per_state = ram_bytes.checked_div(now.distinct).unwrap_or(0);
        let ram_eta_s = self
            .limits
            .memory_bytes
            .filter(|_| now.distinct >= 1_024)
            .and_then(|cap| {
                let growth_bps = dist_s.saturating_mul(b_per_state.max(128));
                cap.saturating_sub(ram_bytes).checked_div(growth_bps)
            });
        let queue_eta_s = if d_queue_s < 0 {
            Some(now.queue / d_queue_s.unsigned_abs().max(1))
        } else {
            None
        };
        let elapsed_s = (elapsed_ms / 1_000) as u64;
        let stage_s = (elapsed_ms.saturating_sub(self.stage_started_ms) / 1_000) as u64;
        let time_left_s = self
            .limits
            .time_seconds
            .map(|max| max.saturating_sub(elapsed_s));

        if snap.max_level >= 64 && d_queue_s > 0 && novelty_pct >= 80 {
            self.unbounded_streak = self.unbounded_streak.saturating_add(1);
        } else {
            self.unbounded_streak = 0;
        }

        let (what_code, signal, decision, what_text, why_text) = classify_live(
            snap,
            stage_s,
            d_queue_s,
            novelty_pct,
            ram_eta_s,
            self.unbounded_streak,
        );

        LiveMetrics {
            what_code,
            signal,
            decision,
            what_text,
            why_text,
            spec: self.spec.clone(),
            stage: snap.stage.as_str(),
            front_level: snap.front_level,
            max_level: snap.max_level,
            run_id: self.run_id.clone(),
            elapsed_s,
            stage_s,
            ram_eta_s,
            queue_eta_s,
            time_left_s,
            workers_busy: snap.workers_busy,
            workers_total: snap.workers_total.max(1),
            generated: now.generated,
            distinct: now.distinct,
            states_s,
            queue: now.queue,
            d_queue_s,
            novelty_pct,
            ram_mib: ram_bytes / (1024 * 1024),
            ram_cap_mib: self.limits.memory_bytes.map(|b| b / (1024 * 1024)),
            b_per_state,
        }
    }
}

fn classify_live(
    snap: Snapshot,
    stage_s: u64,
    d_queue_s: i64,
    novelty_pct: u64,
    ram_eta_s: Option<u64>,
    unbounded_streak: u32,
) -> (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    String,
) {
    if snap.control == Control::Pause {
        return (
            "PAUSING_CHECKPOINT",
            "PAUSING",
            "KEEP",
            "Search is writing a checkpoint before stopping.",
            "Client requested pause with recovery checkpoint.".to_string(),
        );
    }
    if snap.control == Control::Stop {
        return (
            "STOPPING_SEARCH",
            "STOPPING",
            "KEEP",
            "Search is stopping at client request.",
            "Client requested cooperative stop.".to_string(),
        );
    }
    if matches!(
        snap.stage,
        Stage::Liveness | Stage::Replay | Stage::Checkpoint
    ) {
        return (
            "RUNNING_FINALIZE",
            "FINALIZING_LIVENESS",
            "KEEP",
            "State exploration finished and post-checks are running.",
            format!(
                "Stage {} is active after exploring {} distinct states.",
                snap.stage.as_str(),
                snap.distinct
            ),
        );
    }
    if snap.stage == Stage::Init && stage_s >= 15 && snap.generated == 0 {
        return (
            "RUNNING_INIT",
            "INIT_EXPLOSION",
            "STOP",
            "Initial state enumeration exceeds 15 seconds.",
            "Initial predicate has not started breadth-first search.".to_string(),
        );
    }
    if let Some(eta) = ram_eta_s.filter(|&eta| eta <= 30 && d_queue_s >= 0) {
        return (
            "RUNNING_BFS",
            "DIVERGING_MEMORY_RISK",
            "STOP_OR_PAUSE",
            "State queue grows while memory approaches its limit.",
            format!("Novelty rate is {novelty_pct}% and memory reaches limit in {eta}s."),
        );
    }
    if unbounded_streak >= 24 {
        return (
            "RUNNING_BFS",
            "UNBOUNDED_SUSPECTED",
            "STOP",
            "Depth and novelty indicate an unbounded state space.",
            format!(
                "Search reached level {} with {novelty_pct}% novelty and growing queue.",
                snap.max_level
            ),
        );
    }
    if snap.stage == Stage::Bfs && d_queue_s < 0 && novelty_pct <= 10 && snap.generated > 0 {
        return (
            "RUNNING_BFS",
            "CONVERGING",
            "KEEP",
            "State frontier is shrinking toward completion.",
            format!(
                "Novelty rate is {novelty_pct}% and queue drops by {} states/s.",
                d_queue_s.unsigned_abs()
            ),
        );
    }
    (
        "RUNNING_CHECK",
        "STEADY_BOUNDED",
        "KEEP",
        "Model checker is exploring reachable states.",
        format!(
            "Stage {} is active at novelty {novelty_pct}%.",
            snap.stage.as_str()
        ),
    )
}

pub fn render_live_5w2h(m: &LiveMetrics) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "WHAT\t{}\tsignal={}\tproof=no\t{}",
        m.what_code, m.signal, m.what_text
    );
    let _ = writeln!(out, "WHY\t{}", clean_field(&m.why_text));
    let _ = writeln!(
        out,
        "WHERE\tspec={}.tla\tstage={}\tlevel={}..{}",
        clean_field(&m.spec),
        m.stage,
        m.front_level,
        m.max_level
    );
    let ram_eta = m
        .ram_eta_s
        .map_or_else(|| "none".to_string(), |v| v.to_string());
    let q_eta = m
        .queue_eta_s
        .map_or_else(|| "none".to_string(), |v| v.to_string());
    let t_left = m
        .time_left_s
        .map_or_else(|| "none".to_string(), |v| v.to_string());
    let _ = writeln!(
        out,
        "WHEN\trun={}\telapsed_s={}\tstage_s={}\tqueue_eta_s={}\tram_eta_s={}\ttime_left_s={}",
        clean_field(&m.run_id),
        m.elapsed_s,
        m.stage_s,
        q_eta,
        ram_eta,
        t_left
    );
    let eff = (m.workers_busy.saturating_mul(100)) / m.workers_total.max(1);
    let _ = writeln!(
        out,
        "WHO\tworkers_busy={}/{}\tpool_eff_pct={}",
        m.workers_busy, m.workers_total, eff
    );
    let ram_text = match m.ram_cap_mib {
        Some(cap) => format!("{}/{cap}", m.ram_mib),
        None => m.ram_mib.to_string(),
    };
    let dq_sign = if m.d_queue_s >= 0 { "+" } else { "" };
    let _ = writeln!(
        out,
        "HOW_MUCH\tgen={}\tdist={}\tstates_s={}\tqueue={}\td_queue_s={}{}\tnovelty_pct={}\tram_mib={}\tb_per_state={}",
        m.generated,
        m.distinct,
        m.states_s,
        m.queue,
        dq_sign,
        m.d_queue_s,
        m.novelty_pct,
        ram_text,
        m.b_per_state
    );
    let id = clean_field(&m.run_id);
    let _ = writeln!(
        out,
        "HOW\tDECISION={}\tkeep=\"no action\"\tpause=\"tlc-rs --tlcrs-runs pause {id}\"\tstop=\"tlc-rs --tlcrs-runs stop {id}\"",
        m.decision
    );
    out
}
