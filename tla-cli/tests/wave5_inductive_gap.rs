use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

fn tlc_rs_bin() -> &'static str {
    env!("CARGO_BIN_EXE_tlc-rs")
}

fn make_temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "tlcrs-w5-gap-{label}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write_spec(dir: &Path, name: &str, tla: &str, cfg: &str) -> (PathBuf, PathBuf) {
    let tla_path = dir.join(format!("{name}.tla"));
    let cfg_path = dir.join(format!("{name}.cfg"));
    fs::write(&tla_path, tla).expect("write tla");
    fs::write(&cfg_path, cfg).expect("write cfg");
    (tla_path, cfg_path)
}

fn run_gap(tla: &Path, cfg: &Path, extra: &[&str]) -> Output {
    let mut cmd = Command::new(tlc_rs_bin());
    cmd.arg("--tlcrs-inductive-gap");
    cmd.args(extra);
    cmd.args(["-config", cfg.to_str().expect("cfg utf8")]);
    cmd.arg(tla);
    cmd.output().expect("run tlc-rs")
}

fn estimate_tokens(text: &str) -> usize {
    text.split_whitespace().count().max(text.len().div_ceil(4))
}

#[test]
fn inductive_gap_proved_reachable_and_unreachable_exhaustive() {
    let dir = make_temp_dir("core");

    let (tla_ok, cfg_ok) = write_spec(
        &dir,
        "IndOk",
        "---- MODULE IndOk ----\n\
         EXTENDS Integers\n\
         VARIABLE x\n\
         Init == x = 0\n\
         Next == (x < 3 /\\ x' = x + 1) \\/ UNCHANGED x\n\
         Inv == x >= 0 /\\ x <= 3\n\
         ====\n",
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    );
    let out_ok = run_gap(&tla_ok, &cfg_ok, &[]);
    let body_ok = String::from_utf8_lossy(&out_ok.stdout);
    assert_eq!(out_ok.status.code(), Some(0), "{body_ok}");
    assert!(
        body_ok.contains("\"verdict\":\"INDUCTIVE_PROVED\""),
        "{body_ok}"
    );
    assert!(body_ok.contains("\"proof\":true"), "{body_ok}");

    let (tla_bug, cfg_bug) = write_spec(
        &dir,
        "ReachBug",
        "---- MODULE ReachBug ----\n\
         EXTENDS Integers\n\
         VARIABLE x\n\
         Init == x = 0\n\
         Next == x < 5 /\\ x' = x + 1\n\
         Inv == x <= 3\n\
         ====\n",
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    );
    let out_bug = run_gap(&tla_bug, &cfg_bug, &[]);
    let body_bug = String::from_utf8_lossy(&out_bug.stdout);
    assert_eq!(out_bug.status.code(), Some(12), "{body_bug}");
    assert!(
        body_bug.contains("\"verdict\":\"REACHABLE_BUG\""),
        "{body_bug}"
    );
    assert!(body_bug.contains("\"proof\":false"), "{body_bug}");
    assert!(body_bug.contains("\"step_delta\":["), "{body_bug}");

    let (tla_spur, cfg_spur) = write_spec(
        &dir,
        "SpuriousCti",
        "---- MODULE SpuriousCti ----\n\
         EXTENDS Integers\n\
         VARIABLES x, y\n\
         Init == x = 0 /\\ y = 0\n\
         Next == (x = 0 /\\ y = 0 /\\ x' = 1 /\\ y' = 0) \\/ (x = 1 /\\ y = 0 /\\ x' = 0 /\\ y' = 0) \\/ (x = 2 /\\ x' = 9 /\\ y' = y)\n\
         Inv == x <= 2\n\
         ====\n",
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    );
    let out_spur = run_gap(&tla_spur, &cfg_spur, &[]);
    let body_spur = String::from_utf8_lossy(&out_spur.stdout);
    assert_eq!(out_spur.status.code(), Some(17), "{body_spur}");
    assert!(
        body_spur.contains("\"verdict\":\"UNREACHABLE_EXHAUSTIVE\""),
        "{body_spur}"
    );
    assert!(body_spur.contains("\"proof\":false"), "{body_spur}");
    assert!(
        body_spur.contains("\"exact_domain_match\":true"),
        "{body_spur}"
    );
    assert!(
        body_spur.contains("\"zero_constraints\":true"),
        "{body_spur}"
    );
    assert!(
        body_spur.contains("\"view_lossless_or_absent\":true"),
        "{body_spur}"
    );
    assert!(body_spur.contains("\"queue_empty\":true"), "{body_spur}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn inductive_gap_enforces_constraint_view_truncation_and_domain_guards() {
    let dir = make_temp_dir("guards");

    let tla_base = "---- MODULE GuardSpec ----\n\
         EXTENDS Integers\n\
         VARIABLES x, y\n\
         Init == x = 0 /\\ y = 0\n\
         Next == (x = 0 /\\ y = 0 /\\ x' = 1 /\\ y' = 0) \\/ (x = 1 /\\ y = 0 /\\ x' = 0 /\\ y' = 0) \\/ (x = 2 /\\ x' = 9 /\\ y' = y)\n\
         Inv == x <= 2\n\
         C == x < 10\n\
         LossyV == x\n\
         LosslessV == <<x, y>>\n\
         ====\n";

    let (tla_c, cfg_c) = write_spec(
        &dir,
        "GuardSpec",
        tla_base,
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCONSTRAINT C\nCHECK_DEADLOCK FALSE\n",
    );
    let out_c = run_gap(&tla_c, &cfg_c, &[]);
    let body_c = String::from_utf8_lossy(&out_c.stdout);
    assert_eq!(out_c.status.code(), Some(7), "{body_c}");
    assert!(
        body_c.contains("\"verdict\":\"UNKNOWN_BOUNDED\""),
        "{body_c}"
    );
    assert!(body_c.contains("\"zero_constraints\":false"), "{body_c}");
    assert!(body_c.contains("constraint_present"), "{body_c}");

    let cfg_lv = dir.join("LossyView.cfg");
    fs::write(
        &cfg_lv,
        "INIT Init\nNEXT Next\nINVARIANT Inv\nVIEW LossyV\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write lossy cfg");
    let out_lv = run_gap(&tla_c, &cfg_lv, &[]);
    let body_lv = String::from_utf8_lossy(&out_lv.stdout);
    assert_eq!(out_lv.status.code(), Some(7), "{body_lv}");
    assert!(
        body_lv.contains("\"verdict\":\"UNKNOWN_BOUNDED\""),
        "{body_lv}"
    );
    assert!(
        body_lv.contains("\"view_lossless_or_absent\":false"),
        "{body_lv}"
    );
    assert!(body_lv.contains("lossy_view"), "{body_lv}");

    let cfg_okv = dir.join("LosslessView.cfg");
    fs::write(
        &cfg_okv,
        "INIT Init\nNEXT Next\nINVARIANT Inv\nVIEW LosslessV\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write lossless cfg");
    let out_okv = run_gap(&tla_c, &cfg_okv, &[]);
    let body_okv = String::from_utf8_lossy(&out_okv.stdout);
    assert_eq!(out_okv.status.code(), Some(17), "{body_okv}");
    assert!(
        body_okv.contains("\"verdict\":\"UNREACHABLE_EXHAUSTIVE\""),
        "{body_okv}"
    );
    assert!(
        body_okv.contains("\"view_lossless_or_absent\":true"),
        "{body_okv}"
    );

    let cfg_plain = dir.join("Plain.cfg");
    fs::write(
        &cfg_plain,
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write plain cfg");
    let out_trunc = run_gap(
        &tla_c,
        &cfg_plain,
        &["--tlcrs-inductive-gap-max-states", "1"],
    );
    let body_trunc = String::from_utf8_lossy(&out_trunc.stdout);
    assert_eq!(out_trunc.status.code(), Some(7), "{body_trunc}");
    assert!(
        body_trunc.contains("\"verdict\":\"UNKNOWN_BOUNDED\""),
        "{body_trunc}"
    );
    assert!(body_trunc.contains("\"truncated\":true"), "{body_trunc}");

    let (tla_dom, cfg_dom) = write_spec(
        &dir,
        "DomainOpaque",
        "---- MODULE DomainOpaque ----\n\
         EXTENDS Integers, FiniteSets\n\
         VARIABLE s\n\
         Init == s = {1}\n\
         Next == (Cardinality(s) < 2 /\\ s' = s \\union {2}) \\/ UNCHANGED s\n\
         Inv == Cardinality(s) <= 2\n\
         ====\n",
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    );
    let out_dom = run_gap(&tla_dom, &cfg_dom, &[]);
    let body_dom = String::from_utf8_lossy(&out_dom.stdout);
    assert_eq!(out_dom.status.code(), Some(7), "{body_dom}");
    assert!(
        body_dom.contains("\"verdict\":\"UNKNOWN_BOUNDED\""),
        "{body_dom}"
    );
    assert!(
        body_dom.contains("\"exact_domain_match\":false"),
        "{body_dom}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn inductive_gap_handles_symmetry_orbits_and_symbolic_fallback() {
    let dir = make_temp_dir("sym");

    let (tla_sym_ok, cfg_sym_ok) = write_spec(
        &dir,
        "SymUnreach",
        "---- MODULE SymUnreach ----\n\
         EXTENDS Integers, TLC\n\
         CONSTANT NODES\n\
         VARIABLES x, y\n\
         Sym == Permutations(NODES)\n\
         Init == x = 0 /\\ y = 0\n\
         Next == (x = 0 /\\ y = 0 /\\ x' = 1 /\\ y' = 0) \\/ (x = 1 /\\ y = 0 /\\ x' = 0 /\\ y' = 1) \\/ (x = 0 /\\ y = 1 /\\ x' = 0 /\\ y' = 0) \\/ (x = 2 /\\ x' = 9 /\\ y' = y)\n\
         Inv == x <= 2\n\
         ====\n",
        "CONSTANT NODES = {n1, n2}\nINIT Init\nNEXT Next\nINVARIANT Inv\nSYMMETRY Sym\nCHECK_DEADLOCK FALSE\n",
    );
    let out_sym_ok = run_gap(&tla_sym_ok, &cfg_sym_ok, &[]);
    let body_sym_ok = String::from_utf8_lossy(&out_sym_ok.stdout);
    assert_eq!(out_sym_ok.status.code(), Some(17), "{body_sym_ok}");
    assert!(
        body_sym_ok.contains("\"verdict\":\"UNREACHABLE_EXHAUSTIVE\""),
        "{body_sym_ok}"
    );
    assert!(
        body_sym_ok.contains("\"symmetry_active\":true"),
        "{body_sym_ok}"
    );
    assert!(
        body_sym_ok.contains("\"canonical_orbit_checked\":true"),
        "{body_sym_ok}"
    );

    let (tla_sym_bug, cfg_sym_bug) = write_spec(
        &dir,
        "SymBug",
        "---- MODULE SymBug ----\n\
         EXTENDS Integers, TLC\n\
         CONSTANT NODES\n\
         VARIABLES x, y\n\
         Sym == Permutations(NODES)\n\
         Init == x = 0 /\\ y = 1\n\
         Next == (x = 0 /\\ y = 1 /\\ x' = 1 /\\ y' = 2) \\/ (x = 1 /\\ y = 2 /\\ x' = 4 /\\ y' = 2) \\/ UNCHANGED <<x, y>>\n\
         Inv == x <= 2\n\
         ====\n",
        "CONSTANT NODES = {n1, n2}\nINIT Init\nNEXT Next\nINVARIANT Inv\nSYMMETRY Sym\nCHECK_DEADLOCK FALSE\n",
    );
    let out_sym_bug = run_gap(&tla_sym_bug, &cfg_sym_bug, &[]);
    let body_sym_bug = String::from_utf8_lossy(&out_sym_bug.stdout);
    assert_eq!(out_sym_bug.status.code(), Some(12), "{body_sym_bug}");
    assert!(
        body_sym_bug.contains("\"verdict\":\"REACHABLE_BUG\""),
        "{body_sym_bug}"
    );

    let (tla_4f, cfg_4f) = write_spec(
        &dir,
        "Sym4f",
        "---- MODULE Sym4f ----\n\
         EXTENDS Integers\n\
         VARIABLE x\n\
         Init == x = 0\n\
         Next == (x < 4 /\\ x' = x + 1) \\/ UNCHANGED x\n\
         Inv == x <= 2\n\
         ====\n",
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    );
    let out_4f = run_gap(&tla_4f, &cfg_4f, &["--tlcrs-symbolic-depth", "6"]);
    let body_4f = String::from_utf8_lossy(&out_4f.stdout);
    assert_eq!(out_4f.status.code(), Some(12), "{body_4f}");
    assert!(
        body_4f.contains("\"verdict\":\"REACHABLE_BUG\""),
        "{body_4f}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn inductive_gap_caps_step_delta_tokens_and_supports_mcp_readonly() {
    let dir = make_temp_dir("mcp");

    let mut vars = Vec::new();
    let mut inits = Vec::new();
    let mut nexts = Vec::new();
    for i in 0..8 {
        vars.push(format!("v{i}"));
        inits.push(format!("v{i} = 0"));
        nexts.push(format!("v{i}' = v{i} + 1"));
    }
    let tla_long = format!(
        "---- MODULE LongDelta ----\n\
         EXTENDS Integers\n\
         VARIABLES {}\n\
         Init == {}\n\
         Step == v0 < 12 /\\ {}\n\
         Next == Step\n\
         Inv == v0 <= 10\n\
         ====\n",
        vars.join(", "),
        inits.join(" /\\ "),
        nexts.join(" /\\ ")
    );
    let (tla_path, cfg_path) = write_spec(
        &dir,
        "LongDelta",
        &tla_long,
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    );

    let out_cap = run_gap(&tla_path, &cfg_path, &[]);
    let body_cap = String::from_utf8_lossy(&out_cap.stdout);
    assert_eq!(out_cap.status.code(), Some(12), "{body_cap}");
    let delta_start = body_cap.find("\"step_delta\":[").expect("step_delta");
    let delta_slice =
        &body_cap[delta_start + "\"step_delta\":".len()..body_cap.len().saturating_sub(2)];
    assert!(
        estimate_tokens(delta_slice) <= 300,
        "step_delta exceeded 300 tokens: {}",
        estimate_tokens(delta_slice)
    );

    let out_full = run_gap(&tla_path, &cfg_path, &["--tlcrs-inductive-gap-full"]);
    let body_full = String::from_utf8_lossy(&out_full.stdout);
    assert_eq!(out_full.status.code(), Some(12), "{body_full}");
    assert!(
        body_full.contains("\"step_delta_truncated\":false"),
        "{body_full}"
    );

    let root_canon = fs::canonicalize(&dir).expect("canon dir");
    let mut child = Command::new(tlc_rs_bin())
        .args([
            "--tlcrs-mcp",
            "--tlcrs-mcp-mode",
            "readonly",
            "--tlcrs-mcp-root",
            root_canon.to_str().expect("dir utf8"),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn mcp");
    let mut stdin = child.stdin.take().expect("stdin");
    let stdout = child.stdout.take().expect("stdout");
    let mut reader = BufReader::new(stdout);
    let mut send = |line: &str| -> String {
        writeln!(stdin, "{line}").expect("write rpc");
        stdin.flush().expect("flush rpc");
        let mut resp = String::new();
        reader.read_line(&mut resp).expect("read rpc");
        resp
    };
    let list = send("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\"}");
    assert!(list.contains("tlcrs_inductive_gap"), "{list}");
    let call = send("{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"tlcrs_inductive_gap\",\"arguments\":{\"spec\":\"LongDelta.tla\",\"config\":\"LongDelta.cfg\"}}}");
    assert!(call.contains("REACHABLE_BUG"), "{call}");
    assert!(call.contains("\"isError\":false"), "{call}");
    drop(stdin);
    let _ = child.wait();

    let _ = fs::remove_dir_all(&dir);
}
