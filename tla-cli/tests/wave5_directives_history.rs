use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_tlc-rs")
}

fn temp_dir(label: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let dir = std::env::temp_dir().join(format!("tlcrs_wave5_dir_{label}_{pid}_{id}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run_spec(label: &str, name: &str, tla: &str, cfg: &str, extra_args: &[&str]) -> Output {
    let dir = temp_dir(label);
    let tla_path = dir.join(format!("{name}.tla"));
    let cfg_path = dir.join(format!("{name}.cfg"));
    fs::write(&tla_path, tla).unwrap();
    fs::write(&cfg_path, cfg).unwrap();
    let out = Command::new(bin())
        .args(extra_args)
        .arg("-deadlock")
        .arg("-config")
        .arg(&cfg_path)
        .arg(&tla_path)
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&dir);
    out
}

fn combined(out: &Output) -> String {
    format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn valid_history_and_all_directives_pass_default_mode() {
    let tla = r#"---- MODULE GoodHist ----
EXTENDS Naturals
VARIABLES x, h
\* @role history h
\* @domain x CounterValue
\* @domain h AuditTotal
\* @seam command Inc
\* @seam fault Reset
\* @mitigates Safe BoundViolation
Init ==
    /\ x = 0
    /\ h = 0
Inc ==
    /\ x < 2
    /\ x' = x + 1
    /\ h' = (h + x') % 4
Reset ==
    /\ x > 0
    /\ x' = 0
    /\ UNCHANGED h
Next == Inc \/ Reset
vars == <<x, h>>
Spec == Init /\ [][Next]_vars
Safe == x <= 2
====
"#;
    let cfg = "SPECIFICATION Spec\nINVARIANT Safe\n";
    let out = run_spec("good", "GoodHist", tla, cfg, &[]);
    assert_eq!(out.status.code(), Some(0), "{}", combined(&out));
}

#[test]
fn partial_guard_on_history_fails_default_and_passes_classic() {
    let tla = r#"---- MODULE PartialHist ----
EXTENDS Naturals
VARIABLES x, h
\* @role history h
Init == x = 0 /\ h = 0
Inc == x < 3 /\ x' = x + 1 /\ h' = h + 1 /\ h' < 5
Next == Inc
Safe == x <= 3
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Safe\n";
    let def_out = run_spec("partial_def", "PartialHist", tla, cfg, &[]);
    assert_ne!(def_out.status.code(), Some(0), "{}", combined(&def_out));
    assert!(
        combined(&def_out).contains("HISTORY_PARTIAL_OR_MISSING_ASSIGN"),
        "{}",
        combined(&def_out)
    );

    let cls_out = run_spec(
        "partial_cls",
        "PartialHist",
        tla,
        cfg,
        &["--tlcrs-ext=off", "--tlcrs-check-machine-closure=off"],
    );
    assert_eq!(cls_out.status.code(), Some(0), "{}", combined(&cls_out));
}

#[test]
fn original_guard_reading_history_fails_default_and_passes_classic() {
    let tla = r#"---- MODULE ReadHist ----
EXTENDS Naturals
VARIABLES x, h
\* @role history h
Init == x = 0 /\ h = 0
Inc == h < 2 /\ x' = x + 1 /\ h' = h + 1
Next == Inc
Safe == x <= 5
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Safe\n";
    let def_out = run_spec("read_def", "ReadHist", tla, cfg, &[]);
    assert_ne!(def_out.status.code(), Some(0), "{}", combined(&def_out));
    assert!(
        combined(&def_out).contains("HISTORY_READ_IN_ORIGINAL"),
        "{}",
        combined(&def_out)
    );

    let cls_out = run_spec(
        "read_cls",
        "ReadHist",
        tla,
        cfg,
        &["--tlcrs-ext=off", "--tlcrs-check-machine-closure=off"],
    );
    assert_eq!(cls_out.status.code(), Some(0), "{}", combined(&cls_out));
}

#[test]
fn history_in_constraint_view_symmetry_or_wf_fails_default_and_passes_classic() {
    let tla_constraint = r#"---- MODULE MetaConstraint ----
EXTENDS Naturals
VARIABLES x, h
\* @role history h
Init == x = 0 /\ h = 0
Inc == x < 3 /\ x' = x + 1 /\ h' = h + 1
Next == Inc
Bound == h < 3
Safe == x <= 3
====
"#;
    let cfg_constraint = "INIT Init\nNEXT Next\nCONSTRAINT Bound\nINVARIANT Safe\n";
    let out = run_spec(
        "meta_c",
        "MetaConstraint",
        tla_constraint,
        cfg_constraint,
        &[],
    );
    assert_ne!(out.status.code(), Some(0), "{}", combined(&out));
    assert!(
        combined(&out).contains("HISTORY_IN_META_CLAUSE"),
        "{}",
        combined(&out)
    );

    let cls = run_spec(
        "meta_c_cls",
        "MetaConstraint",
        tla_constraint,
        cfg_constraint,
        &["--tlcrs-ext=off", "--tlcrs-check-machine-closure=off"],
    );
    assert_eq!(cls.status.code(), Some(0), "{}", combined(&cls));

    let tla_wf = r#"---- MODULE MetaWf ----
EXTENDS Naturals
VARIABLES x, h
\* @role history h
Init == x = 0 /\ h = 0
Inc == x < 2 /\ x' = x + 1 /\ h' = h + 1
Next == Inc
vars == <<x, h>>
Spec == Init /\ [][Next]_vars /\ WF_vars(Inc)
Safe == x <= 2
====
"#;
    let cfg_wf = "SPECIFICATION Spec\nINVARIANT Safe\n";
    let wf_out = run_spec("meta_wf", "MetaWf", tla_wf, cfg_wf, &[]);
    assert_ne!(wf_out.status.code(), Some(0), "{}", combined(&wf_out));
    assert!(
        combined(&wf_out).contains("HISTORY_IN_META_CLAUSE"),
        "{}",
        combined(&wf_out)
    );
}

#[test]
fn missing_disjunct_update_and_choose_in_history_fail_default() {
    let tla_missing = r#"---- MODULE MissDisj ----
EXTENDS Naturals
VARIABLES x, h
\* @role history h
Init == x = 0 /\ h = 0
A == x = 0 /\ x' = 1 /\ h' = 1
B == x = 1 /\ x' = 0
Next == A \/ B
Safe == x \in {0, 1}
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Safe\n";
    let out = run_spec("miss", "MissDisj", tla_missing, cfg, &[]);
    assert_ne!(out.status.code(), Some(0), "{}", combined(&out));
    assert!(
        combined(&out).contains("HISTORY_PARTIAL_OR_MISSING_ASSIGN"),
        "{}",
        combined(&out)
    );

    let tla_choose = r#"---- MODULE ChooseHist ----
EXTENDS Naturals
VARIABLES x, h
\* @role history h
Init == x = 0 /\ h = 0
A == x = 0 /\ x' = 1 /\ h' = CHOOSE v \in {0, 1} : v > 0
Next == A
Safe == x \in {0, 1}
====
"#;
    let out_c = run_spec("choose", "ChooseHist", tla_choose, cfg, &[]);
    assert_ne!(out_c.status.code(), Some(0), "{}", combined(&out_c));
    assert!(
        combined(&out_c).contains("HISTORY_PARTIAL_OR_MISSING_ASSIGN"),
        "{}",
        combined(&out_c)
    );
}

#[test]
fn bad_directive_syntax_fails_default_and_passes_classic() {
    let tla = r#"---- MODULE BadDir ----
EXTENDS Naturals
VARIABLE x
\* @role history
\* @mitigates Safe
Init == x = 0
Next == x' = x
Safe == x = 0
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Safe\n";
    let def_out = run_spec("baddir_def", "BadDir", tla, cfg, &[]);
    assert_ne!(def_out.status.code(), Some(0), "{}", combined(&def_out));
    assert!(
        combined(&def_out).contains("DIRECTIVE_MISSING_TARGET"),
        "{}",
        combined(&def_out)
    );

    let cls_out = run_spec(
        "baddir_cls",
        "BadDir",
        tla,
        cfg,
        &["--tlcrs-ext=off", "--tlcrs-check-machine-closure=off"],
    );
    assert_eq!(cls_out.status.code(), Some(0), "{}", combined(&cls_out));
}

#[test]
fn prose_at_author_and_block_pragma_are_ignored() {
    let tla = r#"---- MODULE ProseOk ----
EXTENDS Naturals
VARIABLE x
\* @author Leslie Lamport
(*@ @role history missing @*)
Init == x = 0
Next == x' = x
Safe == x = 0
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Safe\n";
    let out = run_spec("prose", "ProseOk", tla, cfg, &[]);
    assert_eq!(out.status.code(), Some(0), "{}", combined(&out));
}
