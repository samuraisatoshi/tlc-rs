use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_tlc-rs")
}

fn temp_dir(label: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let dir = std::env::temp_dir().join(format!("tlcrs_wave5_wit_{label}_{pid}_{id}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run_in(dir: &Path, args: &[&str], cfg: &Path, tla: &Path) -> Output {
    Command::new(bin())
        .current_dir(dir)
        .args(args)
        .arg("-config")
        .arg(cfg)
        .arg(tla)
        .output()
        .unwrap()
}

fn stdout_str(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr_str(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn extract_step_delta(json: &str) -> &str {
    let key = "\"step_delta\":";
    let start = json.find(key).expect("missing step_delta") + key.len();
    let rest = &json[start..];
    let end = rest.rfind('}').expect("missing closing brace");
    rest[..end].trim()
}

fn estimate_tokens(text: &str) -> usize {
    let mut word_punct = 0usize;
    let mut in_word = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            if !in_word {
                word_punct += 1;
                in_word = true;
            }
        } else {
            in_word = false;
            if !ch.is_ascii_whitespace() {
                word_punct += 1;
            }
        }
    }
    word_punct.max(text.len().div_ceil(4))
}

#[test]
fn witness_finds_non_shortest_p1_prefix_via_product_space() {
    let dir = temp_dir("prefix");
    let tla = dir.join("PrefixSpec.tla");
    let cfg = dir.join("PrefixSpec.cfg");
    fs::write(
        &tla,
        r#"---- MODULE PrefixSpec ----
VARIABLE node
Init == node = "s0"
ToDead == node = "s0" /\ node' = "s1_dead"
ToMid == node = "s0" /\ node' = "s1_mid"
ToOk == node = "s1_mid" /\ node' = "s1_ok"
ToGoal == node = "s1_ok" /\ node' = "s2_goal"
Next == ToDead \/ ToMid \/ ToOk \/ ToGoal
P1 == node \in {"s1_dead", "s1_ok"}
P2 == node = "s2_goal"
====
"#,
    )
    .unwrap();
    fs::write(&cfg, "INIT Init\nNEXT Next\n").unwrap();

    let out = run_in(&dir, &["--tlcrs-witness", "P1,P2"], &cfg, &tla);
    let _ = fs::remove_dir_all(&dir);

    assert_eq!(out.status.code(), Some(0), "{}", stderr_str(&out));
    let js = stdout_str(&out);
    assert!(js.trim_start().starts_with('{'), "{js}");
    assert!(js.contains("\"schema\":\"tlcrs.witness.v1\""), "{js}");
    assert!(js.contains("\"verdict\":\"WITNESS_FOUND\""), "{js}");
    assert!(js.contains("\"proof\":false"), "{js}");
    assert!(js.contains("\"step_delta_truncated\":false"), "{js}");
    assert!(js.contains("\\\"s1_mid\\\""), "{js}");
    assert!(js.contains("\\\"s1_ok\\\""), "{js}");
    assert!(js.contains("\\\"s2_goal\\\""), "{js}");
    assert!(!js.contains("\\\"s1_dead\\\""), "{js}");
}

#[test]
fn witness_revisits_state_at_higher_stage_after_waypoint_cycle() {
    let dir = temp_dir("cycle");
    let tla = dir.join("CycleSpec.tla");
    let cfg = dir.join("CycleSpec.cfg");
    fs::write(
        &tla,
        r#"---- MODULE CycleSpec ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
GoOne == x = 0 /\ x' = 1
BackZero == x = 1 /\ x' = 0
GoTwo == x = 0 /\ x' = 2
Next == GoOne \/ BackZero \/ GoTwo
P1 == x = 1
P2 == x = 2
====
"#,
    )
    .unwrap();
    fs::write(&cfg, "INIT Init\nNEXT Next\n").unwrap();

    let out = run_in(&dir, &["--tlcrs-witness", "P1,P2"], &cfg, &tla);
    let _ = fs::remove_dir_all(&dir);

    assert_eq!(out.status.code(), Some(0), "{}", stderr_str(&out));
    let js = stdout_str(&out);
    assert!(js.contains("\"verdict\":\"WITNESS_FOUND\""), "{js}");
    assert!(js.contains("\"matched\":[\"P1\"]"), "{js}");
    assert!(js.contains("\"matched\":[\"P2\"]"), "{js}");
    assert!(js.contains("\"total_steps\":4"), "{js}");
}

#[test]
fn witness_reports_unreachable_exhaustive_when_complete() {
    let dir = temp_dir("unreach");
    let tla = dir.join("UnreachSpec.tla");
    let cfg = dir.join("UnreachSpec.cfg");
    fs::write(
        &tla,
        r#"---- MODULE UnreachSpec ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Inc == x < 2 /\ x' = x + 1
Next == Inc
P1 == x = 2
P2 == x = 1
====
"#,
    )
    .unwrap();
    fs::write(&cfg, "INIT Init\nNEXT Next\n").unwrap();

    let out = run_in(&dir, &["--tlcrs-witness", "P1,P2"], &cfg, &tla);
    let _ = fs::remove_dir_all(&dir);

    assert_eq!(out.status.code(), Some(8), "{}", stdout_str(&out));
    let js = stdout_str(&out);
    assert!(
        js.contains("\"verdict\":\"WITNESS_UNREACHABLE_EXHAUSTIVE\""),
        "{js}"
    );
    assert!(js.contains("\"exhaustive\":true"), "{js}");
    assert!(js.contains("\"truncated\":false"), "{js}");
    assert!(js.contains("\"queue_remaining\":0"), "{js}");
}

#[test]
fn witness_reports_inconclusive_bounded_on_depth_state_or_constraint_truncation() {
    let dir = temp_dir("bounded");
    let tla = dir.join("BoundedSpec.tla");
    let cfg_plain = dir.join("BoundedSpec.cfg");
    let cfg_con = dir.join("BoundedCon.cfg");
    fs::write(
        &tla,
        r#"---- MODULE BoundedSpec ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Step == x < 4 /\ x' = x + 1
Next == Step
P1 == x = 2
P2 == x = 4
Small == x < 3
====
"#,
    )
    .unwrap();
    fs::write(&cfg_plain, "INIT Init\nNEXT Next\n").unwrap();
    fs::write(&cfg_con, "INIT Init\nNEXT Next\nCONSTRAINT Small\n").unwrap();

    let o_depth = run_in(
        &dir,
        &["-depth", "1", "--tlcrs-witness", "P1,P2"],
        &cfg_plain,
        &tla,
    );
    let o_states = run_in(
        &dir,
        &[
            "--tlcrs-witness",
            "P1,P2",
            "--tlcrs-witness-max-states",
            "2",
        ],
        &cfg_plain,
        &tla,
    );
    let o_con = run_in(&dir, &["--tlcrs-witness", "P1,P2"], &cfg_con, &tla);
    let _ = fs::remove_dir_all(&dir);

    for (label, out, reason) in [
        ("depth", o_depth, "max_depth"),
        ("states", o_states, "max_states"),
        ("constraint", o_con, "state_constraint"),
    ] {
        assert_eq!(out.status.code(), Some(7), "{label}: {}", stdout_str(&out));
        let js = stdout_str(&out);
        assert!(
            js.contains("\"verdict\":\"WITNESS_INCONCLUSIVE_BOUNDED\""),
            "{label}: {js}"
        );
        assert!(js.contains("\"exhaustive\":false"), "{label}: {js}");
        assert!(js.contains("\"truncated\":true"), "{label}: {js}");
        assert!(
            js.contains(&format!("\"truncation_reason\":\"{reason}\"")),
            "{label}: {js}"
        );
    }
}

#[test]
fn witness_caps_step_delta_at_300_tokens_and_full_dumps_all() {
    let dir = temp_dir("cap");
    let tla = dir.join("WideSpec.tla");
    let cfg = dir.join("WideSpec.cfg");
    fs::write(
        &tla,
        r#"---- MODULE WideSpec ----
EXTENDS Naturals
VARIABLES stepIdx, payloadA, payloadB, payloadC
Init ==
    /\ stepIdx = 0
    /\ payloadA = "initial_alpha_value"
    /\ payloadB = "initial_bravo_value"
    /\ payloadC = "initial_charlie_value"
Advance ==
    /\ stepIdx < 16
    /\ stepIdx' = stepIdx + 1
    /\ payloadA' = IF stepIdx % 2 = 0 THEN "even_alpha_state" ELSE "odd_alpha_state"
    /\ payloadB' = IF stepIdx % 3 = 0 THEN "mod3_bravo_state" ELSE "other_bravo_state"
    /\ payloadC' = "updated_charlie_state"
Next == Advance
P1 == stepIdx = 8
P2 == stepIdx = 16
====
"#,
    )
    .unwrap();
    fs::write(&cfg, "INIT Init\nNEXT Next\n").unwrap();

    let o_compact = run_in(&dir, &["--tlcrs-witness", "P1,P2"], &cfg, &tla);
    let o_full = run_in(
        &dir,
        &["--tlcrs-witness", "P1,P2", "--tlcrs-witness-full"],
        &cfg,
        &tla,
    );
    let _ = fs::remove_dir_all(&dir);

    assert_eq!(
        o_compact.status.code(),
        Some(0),
        "{}",
        stderr_str(&o_compact)
    );
    assert_eq!(o_full.status.code(), Some(0), "{}", stderr_str(&o_full));

    let jc = stdout_str(&o_compact);
    let jf = stdout_str(&o_full);
    assert!(jc.contains("\"step_delta_truncated\":true"), "{jc}");
    let delta_c = extract_step_delta(&jc);
    assert!(
        estimate_tokens(delta_c) <= 300,
        "step_delta token estimate {} exceeded 300: {delta_c}",
        estimate_tokens(delta_c)
    );
    assert!(jf.contains("\"step_delta_truncated\":false"), "{jf}");
    assert!(jf.contains("\"step\":17"), "{jf}");
    assert!(jf.contains("\"step\":5"), "{jf}");
}

#[test]
fn witness_rejects_more_than_8_waypoints_and_unknown_or_action_predicates() {
    let dir = temp_dir("errors");
    let tla = dir.join("ErrSpec.tla");
    let cfg = dir.join("ErrSpec.cfg");
    fs::write(
        &tla,
        r#"---- MODULE ErrSpec ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x < 1 /\ x' = x + 1
ActPred == x' = x + 1
====
"#,
    )
    .unwrap();
    fs::write(&cfg, "INIT Init\nNEXT Next\n").unwrap();

    let o_9 = run_in(
        &dir,
        &["--tlcrs-witness", "W1,W2,W3,W4,W5,W6,W7,W8,W9"],
        &cfg,
        &tla,
    );
    let o_undef = run_in(&dir, &["--tlcrs-witness", "NoSuchPred"], &cfg, &tla);
    let o_act = run_in(&dir, &["--tlcrs-witness", "ActPred"], &cfg, &tla);
    let o_conflict = run_in(
        &dir,
        &["--tlcrs-witness", "Init", "--tlcrs-blueprint-json"],
        &cfg,
        &tla,
    );
    let o_orphan_full = run_in(&dir, &["--tlcrs-witness-full"], &cfg, &tla);
    let _ = fs::remove_dir_all(&dir);

    assert_eq!(o_9.status.code(), Some(1), "{}", stderr_str(&o_9));
    assert_eq!(o_undef.status.code(), Some(150), "{}", stdout_str(&o_undef));
    assert_eq!(o_act.status.code(), Some(150), "{}", stdout_str(&o_act));
    assert_eq!(
        o_conflict.status.code(),
        Some(1),
        "{}",
        stderr_str(&o_conflict)
    );
    assert_eq!(
        o_orphan_full.status.code(),
        Some(1),
        "{}",
        stderr_str(&o_orphan_full)
    );
}
