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
    let dir = std::env::temp_dir().join(format!("tlcrs_wave5_bp_{label}_{pid}_{id}"));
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

fn extract_evidence_hash(json: &str) -> String {
    let key = "\"evidence_hash\":\"";
    let start = json.find(key).expect("missing evidence_hash") + key.len();
    let rest = &json[start..];
    let end = rest.find('"').expect("unterminated evidence_hash");
    rest[..end].to_string()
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
fn blueprint_json_is_deterministic_and_compact_under_400_tokens() {
    let dir = temp_dir("det");
    let tla = dir.join("CounterBp.tla");
    let cfg = dir.join("CounterBp.cfg");
    fs::write(
        &tla,
        r#"---- MODULE CounterBp ----
EXTENDS Naturals
CONSTANT Limit
VARIABLES x, h
\* @role history h
\* @domain x CounterValue
\* @seam command Inc
\* @mitigates Safe BoundViolation
Init == x = 0 /\ h = 0
Inc == x < Limit /\ x' = x + 1 /\ h' = (h + 1) % 4
Next == Inc
Safe == x <= Limit
====
"#,
    )
    .unwrap();
    fs::write(
        &cfg,
        "CONSTANT Limit = 2\nINIT Init\nNEXT Next\nINVARIANT Safe\n",
    )
    .unwrap();

    let out1 = run_in(&dir, &["--tlcrs-blueprint-json"], &cfg, &tla);
    let out2 = run_in(&dir, &["--tlcrs-blueprint-json"], &cfg, &tla);
    let _ = fs::remove_dir_all(&dir);

    assert_eq!(out1.status.code(), Some(0), "{}", stderr_str(&out1));
    assert_eq!(out2.status.code(), Some(0), "{}", stderr_str(&out2));
    let j1 = stdout_str(&out1);
    let j2 = stdout_str(&out2);
    assert_eq!(j1, j2);
    assert!(j1.contains("\"schema\":\"tlcrs.blueprint.v1\""), "{j1}");
    assert!(j1.contains("\"compact\":true"), "{j1}");
    assert!(j1.contains("\"proof\":false"), "{j1}");
    assert!(j1.contains("\"role\":\"history\""), "{j1}");
    assert!(j1.contains("\"role\":\"domain\""), "{j1}");
    assert!(j1.contains("\"seam\":\"command\""), "{j1}");
    assert!(j1.contains("\"status\":\"UNVERIFIED_STATIC\""), "{j1}");
    assert!(j1.contains("\"concept\":\"CounterValue\""), "{j1}");
    let lower = j1.to_ascii_lowercase();
    assert!(!lower.contains("parabok"));
    assert!(!lower.contains("mans"));
    assert!(!lower.contains("agpl"));
    assert!(
        estimate_tokens(&j1) <= 400,
        "token estimate {} exceeded 400: {j1}",
        estimate_tokens(&j1)
    );
}

#[test]
fn evidence_hash_ignores_prose_and_invalidates_on_code_directive_imports_cfg_and_flags() {
    let dir = temp_dir("hash");
    let ext_mod = dir.join("ExtLib.tla");
    let inst_mod = dir.join("InstLib.tla");
    let tla = dir.join("RootHash.tla");
    let cfg = dir.join("RootHash.cfg");

    let ext_base = "---- MODULE ExtLib ----\nEXTENDS Naturals\nHelper(n) == n + 1\n====\n";
    let inst_base =
        "---- MODULE InstLib ----\nEXTENDS Naturals\nCONSTANT K\nBump(n) == n + K\n====\n";
    let root_base = r#"---- MODULE RootHash ----
EXTENDS Naturals, ExtLib
CONSTANT Limit
VARIABLES x, y
I == INSTANCE InstLib WITH K <- 1
\* @domain x BaseTerm
\* prose comment one
Init == x = 0 /\ y = 0
StepX == x < Limit /\ x' = Helper(x) /\ UNCHANGED y
StepY == y < Limit /\ y' = I!Bump(y) /\ UNCHANGED x
Next == StepX \/ StepY
Safe == x <= Limit /\ y <= Limit
====
"#;
    let cfg_base = "CONSTANT Limit = 2\nINIT Init\nNEXT Next\nINVARIANT Safe\n";

    fs::write(&ext_mod, ext_base).unwrap();
    fs::write(&inst_mod, inst_base).unwrap();
    fs::write(&tla, root_base).unwrap();
    fs::write(&cfg, cfg_base).unwrap();

    let o_bp = run_in(&dir, &["--tlcrs-blueprint-json"], &cfg, &tla);
    let o_full = run_in(&dir, &["--tlcrs-blueprint-full"], &cfg, &tla);
    let o_metrics = run_in(&dir, &["--tlcrs-metrics-json"], &cfg, &tla);
    assert_eq!(o_bp.status.code(), Some(0), "{}", stderr_str(&o_bp));
    assert_eq!(o_full.status.code(), Some(0), "{}", stderr_str(&o_full));
    assert_eq!(
        o_metrics.status.code(),
        Some(0),
        "{}",
        stderr_str(&o_metrics)
    );
    let h_base = extract_evidence_hash(&stdout_str(&o_bp));
    assert_eq!(h_base, extract_evidence_hash(&stdout_str(&o_full)));
    assert_eq!(h_base, extract_evidence_hash(&stdout_str(&o_metrics)));
    assert!(
        stdout_str(&o_bp).contains("\"ExtLib\""),
        "{}",
        stdout_str(&o_bp)
    );
    assert!(
        stdout_str(&o_bp).contains("\"InstLib\""),
        "{}",
        stdout_str(&o_bp)
    );

    fs::write(
        &tla,
        root_base.replace(
            "\\* prose comment one",
            "\\* prose comment two\n(* block prose *)",
        ),
    )
    .unwrap();
    let o_prose = run_in(&dir, &["--tlcrs-blueprint-json"], &cfg, &tla);
    assert_eq!(o_prose.status.code(), Some(0), "{}", stderr_str(&o_prose));
    assert_eq!(h_base, extract_evidence_hash(&stdout_str(&o_prose)));

    fs::write(&tla, root_base.replace("BaseTerm", "ChangedTerm")).unwrap();
    let o_dir = run_in(&dir, &["--tlcrs-blueprint-json"], &cfg, &tla);
    assert_eq!(o_dir.status.code(), Some(0), "{}", stderr_str(&o_dir));
    assert_ne!(h_base, extract_evidence_hash(&stdout_str(&o_dir)));

    fs::write(&tla, root_base).unwrap();
    fs::write(&ext_mod, ext_base.replace("n + 1", "n + 2")).unwrap();
    let o_ext = run_in(&dir, &["--tlcrs-blueprint-json"], &cfg, &tla);
    assert_eq!(o_ext.status.code(), Some(0), "{}", stderr_str(&o_ext));
    assert_ne!(h_base, extract_evidence_hash(&stdout_str(&o_ext)));

    fs::write(&ext_mod, ext_base).unwrap();
    fs::write(&inst_mod, inst_base.replace("n + K", "n + K + 0")).unwrap();
    let o_inst = run_in(&dir, &["--tlcrs-blueprint-json"], &cfg, &tla);
    assert_eq!(o_inst.status.code(), Some(0), "{}", stderr_str(&o_inst));
    assert_ne!(h_base, extract_evidence_hash(&stdout_str(&o_inst)));

    fs::write(&inst_mod, inst_base).unwrap();
    fs::write(&cfg, cfg_base.replace("Limit = 2", "Limit = 3")).unwrap();
    let o_cfg = run_in(&dir, &["--tlcrs-blueprint-json"], &cfg, &tla);
    assert_eq!(o_cfg.status.code(), Some(0), "{}", stderr_str(&o_cfg));
    assert_ne!(h_base, extract_evidence_hash(&stdout_str(&o_cfg)));

    fs::write(&cfg, cfg_base).unwrap();
    let o_dl = run_in(&dir, &["-deadlock", "--tlcrs-blueprint-json"], &cfg, &tla);
    assert_eq!(o_dl.status.code(), Some(0), "{}", stderr_str(&o_dl));
    assert_ne!(h_base, extract_evidence_hash(&stdout_str(&o_dl)));

    let o_ext_off = run_in(
        &dir,
        &["--tlcrs-ext=off", "--tlcrs-blueprint-json"],
        &cfg,
        &tla,
    );
    assert_eq!(
        o_ext_off.status.code(),
        Some(0),
        "{}",
        stderr_str(&o_ext_off)
    );
    assert_ne!(h_base, extract_evidence_hash(&stdout_str(&o_ext_off)));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn blueprint_json_caps_large_spec_at_400_tokens_while_full_emits_all() {
    let dir = temp_dir("large");
    let tla = dir.join("LargeBp.tla");
    let cfg = dir.join("LargeBp.cfg");

    let mut vars = Vec::new();
    let mut init = Vec::new();
    let mut acts = Vec::new();
    let mut next_parts = Vec::new();
    let mut dir_lines = Vec::new();
    for i in 0..14 {
        let v = format!("stateVar{i}");
        let a = format!("DoAction{i}");
        vars.push(v.clone());
        init.push(format!("{v} = 0"));
        acts.push(format!(
            "{a} == {v} < 2 /\\ {v}' = {v} + 1 /\\ UNCHANGED <<{}>>",
            (0..14)
                .filter(|&j| j != i)
                .map(|j| format!("stateVar{j}"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
        next_parts.push(a.clone());
        dir_lines.push(format!("\\* @domain {v} DomainConcept{i}"));
        dir_lines.push(format!("\\* @seam command {a}"));
    }
    let body = format!(
        "---- MODULE LargeBp ----\nEXTENDS Naturals\nVARIABLES {}\n{}\nInit == {}\n{}\nNext == {}\nSafe == stateVar0 <= 2\n====\n",
        vars.join(", "),
        dir_lines.join("\n"),
        init.join(" /\\ "),
        acts.join("\n"),
        next_parts.join(" \\/ "),
    );
    fs::write(&tla, body).unwrap();
    fs::write(&cfg, "INIT Init\nNEXT Next\nINVARIANT Safe\n").unwrap();

    let o_compact = run_in(&dir, &["--tlcrs-blueprint-json"], &cfg, &tla);
    let o_full = run_in(&dir, &["--tlcrs-blueprint-full"], &cfg, &tla);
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
    assert!(jc.contains("\"compact\":true"), "{jc}");
    assert!(jc.contains("\"truncated\":true"), "{jc}");
    assert!(
        estimate_tokens(&jc) <= 400,
        "compact token estimate {} exceeded 400: {jc}",
        estimate_tokens(&jc)
    );
    assert!(jf.contains("\"compact\":false"), "{jf}");
    assert!(jf.contains("\"truncated\":false"), "{jf}");
    assert!(jf.contains("stateVar13"), "{jf}");
    assert!(jf.contains("DoAction13"), "{jf}");
    assert!(jf.contains("DomainConcept13"), "{jf}");
    assert_eq!(extract_evidence_hash(&jc), extract_evidence_hash(&jf));
}

#[test]
fn metrics_json_emits_tlcrs_metrics_v1_schema_and_exact_counts() {
    let dir = temp_dir("metrics");
    let tla = dir.join("MetricsSpec.tla");
    let cfg = dir.join("MetricsSpec.cfg");
    fs::write(
        &tla,
        r#"---- MODULE MetricsSpec ----
EXTENDS Naturals
CONSTANT Limit
VARIABLES x, y, h
\* @role history h
\* @seam command IncX
\* @seam fault ResetY
Init == x = 0 /\ y = 0 /\ h = 0
IncX == x < Limit /\ x' = x + 1 /\ y' = y /\ h' = (h + 1) % 4
ResetY == y > 0 /\ y' = 0 /\ x' = x /\ h' = h
Next == IncX \/ ResetY
Safe == x <= Limit
====
"#,
    )
    .unwrap();
    fs::write(
        &cfg,
        "CONSTANT Limit = 2\nINIT Init\nNEXT Next\nINVARIANT Safe\n",
    )
    .unwrap();

    let out = run_in(&dir, &["--tlcrs-metrics-json"], &cfg, &tla);
    let _ = fs::remove_dir_all(&dir);

    assert_eq!(out.status.code(), Some(0), "{}", stderr_str(&out));
    let js = stdout_str(&out);
    assert!(js.contains("\"schema\":\"tlcrs.metrics.v1\""), "{js}");
    assert!(js.contains("\"proof\":false"), "{js}");
    assert!(js.contains("\"vars\":3"), "{js}");
    assert!(js.contains("\"consts\":1"), "{js}");
    assert!(js.contains("\"actions\":2"), "{js}");
    assert!(js.contains("\"invariants\":1"), "{js}");
    assert!(js.contains("\"properties\":0"), "{js}");
    assert!(js.contains("\"history_vars\":1"), "{js}");
    assert!(js.contains("\"fault_seams\":1"), "{js}");
    assert!(js.contains("\"command_seams\":1"), "{js}");
    assert!(js.contains("\"directives_ok\":true"), "{js}");
    assert!(js.contains("\"history_sound\":true"), "{js}");
}

#[test]
fn blueprint_rejects_unsound_history_and_ext_off_ignores_directives() {
    let dir = temp_dir("unsound");
    let tla = dir.join("BadHistBp.tla");
    let cfg = dir.join("BadHistBp.cfg");
    fs::write(
        &tla,
        r#"---- MODULE BadHistBp ----
EXTENDS Naturals
VARIABLES x, h
\* @role history h
Init == x = 0 /\ h = 0
Inc == h < 2 /\ x' = x + 1 /\ h' = h + 1
Next == Inc
Safe == x <= 3
====
"#,
    )
    .unwrap();
    fs::write(&cfg, "INIT Init\nNEXT Next\nINVARIANT Safe\n").unwrap();

    let o_def = run_in(&dir, &["--tlcrs-blueprint-json"], &cfg, &tla);
    let o_off = run_in(
        &dir,
        &["--tlcrs-ext=off", "--tlcrs-blueprint-json"],
        &cfg,
        &tla,
    );
    let _ = fs::remove_dir_all(&dir);

    assert_eq!(o_def.status.code(), Some(150), "{}", stdout_str(&o_def));
    assert!(
        stdout_str(&o_def).contains("HISTORY_SOUNDNESS_VIOLATION"),
        "{}",
        stdout_str(&o_def)
    );
    assert_eq!(o_off.status.code(), Some(0), "{}", stderr_str(&o_off));
    assert!(
        stdout_str(&o_off).contains("\"history_vars\":0"),
        "{}",
        stdout_str(&o_off)
    );
}

#[test]
fn blueprint_rejects_conflicting_cli_combinations() {
    let dir = temp_dir("conflict");
    let tla = dir.join("ConflictBp.tla");
    let cfg = dir.join("ConflictBp.cfg");
    fs::write(
        &tla,
        "---- MODULE ConflictBp ----\nVARIABLE x\nInit == x = 0\nNext == x' = x\n====\n",
    )
    .unwrap();
    fs::write(&cfg, "INIT Init\nNEXT Next\n").unwrap();

    let o1 = run_in(
        &dir,
        &["--tlcrs-blueprint-json", "--tlcrs-metrics-json"],
        &cfg,
        &tla,
    );
    let o2 = run_in(
        &dir,
        &["--tlcrs-blueprint-json=off", "--tlcrs-blueprint-full"],
        &cfg,
        &tla,
    );
    let o3 = run_in(
        &dir,
        &["--tlcrs-blueprint-json", "--tlcrs-audit"],
        &cfg,
        &tla,
    );
    let _ = fs::remove_dir_all(&dir);

    assert_eq!(o1.status.code(), Some(1), "{}", stderr_str(&o1));
    assert_eq!(o2.status.code(), Some(1), "{}", stderr_str(&o2));
    assert_eq!(o3.status.code(), Some(1), "{}", stderr_str(&o3));
}
