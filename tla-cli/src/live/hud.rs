use std::collections::BTreeMap;
use std::fmt::Write as _;

pub fn render_hud(tsv_text: &str) -> String {
    let fields = parse_5w2h_tokens(tsv_text);
    let get = |k: &str| fields.get(k).map(String::as_str).unwrap_or("-");
    let novelty: u64 = get("novelty_pct").parse().unwrap_or(0).min(100);
    let pool_eff: u64 = get("pool_eff_pct").parse().unwrap_or(0).min(100);

    let mut out = String::new();
    let _ = writeln!(
        out,
        "========================================================================"
    );
    let _ = writeln!(
        out,
        " tlc-rs LIVE MONITOR | run: {} | spec: {}",
        get("run"),
        get("spec")
    );
    let _ = writeln!(
        out,
        "------------------------------------------------------------------------"
    );
    let _ = writeln!(
        out,
        " STATUS   : {}  [signal={} -> DECISION={}]",
        get("what_code"),
        get("signal"),
        get("DECISION")
    );
    let _ = writeln!(out, " SUMMARY  : {}", get("what_text"));
    let _ = writeln!(out, " REASON   : {}", get("why"));
    let _ = writeln!(
        out,
        "------------------------------------------------------------------------"
    );
    let _ = writeln!(
        out,
        " STAGE    : {:<14} | LEVEL   : {:<12} | ELAPSED : {}s",
        get("stage"),
        get("level"),
        get("elapsed_s")
    );
    let _ = writeln!(
        out,
        " STATES   : {} distinct / {} generated ({} states/s)",
        get("dist"),
        get("gen"),
        get("states_s")
    );
    let fmt_eta = |raw: &str| {
        if raw == "none" || raw == "-" {
            raw.to_string()
        } else {
            format!("{raw}s")
        }
    };
    let _ = writeln!(
        out,
        " QUEUE    : {} ({} states/s) | drain ETA: {}",
        get("queue"),
        get("d_queue_s"),
        fmt_eta(get("queue_eta_s"))
    );
    let _ = writeln!(
        out,
        " MEMORY   : {} MiB ({} B/state) | cap ETA: {}",
        get("ram_mib"),
        get("b_per_state"),
        fmt_eta(get("ram_eta_s"))
    );
    let _ = writeln!(out, " NOVELTY  : [{}] {:>3}%", bar(novelty, 24), novelty);
    let _ = writeln!(
        out,
        " WORKERS  : [{}] {:>3}% ({})",
        bar(pool_eff, 24),
        pool_eff,
        get("workers_busy")
    );
    let _ = writeln!(
        out,
        "------------------------------------------------------------------------"
    );
    let _ = writeln!(
        out,
        " CONTROLS : pause -> tlc-rs --tlcrs-runs pause {}",
        get("run")
    );
    let _ = writeln!(
        out,
        "            stop  -> tlc-rs --tlcrs-runs stop {}",
        get("run")
    );
    let _ = writeln!(
        out,
        "========================================================================"
    );
    out
}

fn bar(pct: u64, width: usize) -> String {
    let filled = ((pct as usize) * width) / 100;
    let mut s = String::with_capacity(width);
    for i in 0..width {
        s.push(if i < filled { '#' } else { '.' });
    }
    s
}

fn parse_5w2h_tokens(text: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for line in text.lines() {
        let mut cols = line.split('\t');
        let Some(tag) = cols.next() else {
            continue;
        };
        match tag {
            "WHAT" => {
                if let Some(code) = cols.next() {
                    map.insert("what_code".to_string(), code.to_string());
                }
                for col in cols {
                    if let Some((k, v)) = col.split_once('=') {
                        map.insert(k.to_string(), v.to_string());
                    } else {
                        map.insert("what_text".to_string(), col.to_string());
                    }
                }
            }
            "WHY" => {
                if let Some(why) = cols.next() {
                    map.insert("why".to_string(), why.to_string());
                }
            }
            "WHERE" | "WHEN" | "WHO" | "HOW_MUCH" | "HOW" => {
                for col in cols {
                    if let Some((k, v)) = col.split_once('=') {
                        if !v.starts_with('"') {
                            map.insert(k.to_string(), v.to_string());
                        }
                    }
                }
            }
            _ => {}
        }
    }
    map
}
