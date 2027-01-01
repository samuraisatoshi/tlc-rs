use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_tlc-rs")
}

fn temp_dir(label: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let dir = std::env::temp_dir().join(format!("tlcrs_wave5_ref_{label}_{pid}_{id}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn json_path(p: &Path) -> String {
    p.display().to_string().replace('\\', "\\\\")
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

fn write_clean_pair(dir: &Path) -> (PathBuf, PathBuf) {
    let abs = dir.join("AbsCounter.tla");
    let imp = dir.join("ImplCounter.tla");
    let cfg = dir.join("ImplCounter.cfg");
    fs::write(
        &abs,
        r#"---- MODULE AbsCounter ----
EXTENDS Naturals
VARIABLE v
\* @domain v CounterState
Init == v = 0
Inc == v < 2 /\ v' = v + 1
Reset == v > 0 /\ v' = 0
Next == Inc \/ Reset
vars == <<v>>
Spec == Init /\ [][Next]_vars
====
"#,
    )
    .unwrap();
    fs::write(
        &imp,
        r#"---- MODULE ImplCounter ----
EXTENDS Naturals
VARIABLES x, h
\* @role history h
\* @domain x CounterState
\* @mitigates Safe BoundOverflow
Abs == INSTANCE AbsCounter WITH v <- x
Init == x = 0 /\ h = 0
Inc == x < 2 /\ x' = x + 1 /\ h' = (h + 1) % 4
Reset == x > 0 /\ x' = 0 /\ UNCHANGED h
Next == Inc \/ Reset
vars == <<x, h>>
Spec == Init /\ [][Next]_vars
Safe == x <= 2
RefinesAbs == Abs!Spec
====
"#,
    )
    .unwrap();
    fs::write(
        &cfg,
        "SPECIFICATION Spec\nINVARIANT Safe\nPROPERTY RefinesAbs\n",
    )
    .unwrap();
    (imp, cfg)
}

#[test]
fn refinement_passes_with_mitigation_verified_and_zero_drift() {
    let dir = temp_dir("ok");
    let (imp, cfg) = write_clean_pair(&dir);
    let out = run_in(&dir, &["--tlcrs-check-refinement"], &cfg, &imp);
    let _ = fs::remove_dir_all(&dir);

    assert_eq!(out.status.code(), Some(0), "{}", stderr_str(&out));
    let js = stdout_str(&out);
    assert!(js.trim_start().starts_with('{'), "{js}");
    assert!(js.contains("\"schema\":\"tlcrs.refinement.v1\""), "{js}");
    assert!(js.contains("\"verdict\":\"REFINEMENT_OK\""), "{js}");
    assert!(js.contains("\"proof\":true"), "{js}");
    assert!(js.contains("\"refinement_ok\":true"), "{js}");
    assert!(js.contains("\"vacuity_checked\":true"), "{js}");
    assert!(js.contains("\"vacuity_count\":0"), "{js}");
    assert!(js.contains("\"constraints_active\":false"), "{js}");
    assert!(js.contains("\"status\":\"MITIGATION_VERIFIED\""), "{js}");
    assert!(js.contains("\"domain_drift\":[]"), "{js}");
}

#[test]
fn refinement_emits_ontology_domain_drift_on_dropped_and_split_concepts() {
    let dir = temp_dir("drift");
    let abs = dir.join("AbsDom.tla");
    let imp = dir.join("ImplDom.tla");
    let cfg = dir.join("ImplDom.cfg");
    fs::write(
        &abs,
        r#"---- MODULE AbsDom ----
EXTENDS Naturals
VARIABLE v
\* @domain v DroppedConcept
\* @domain v SplitConcept
Init == v = 0
Next == v < 1 /\ v' = v + 1
vars == <<v>>
Spec == Init /\ [][Next]_vars
====
"#,
    )
    .unwrap();
    fs::write(
        &imp,
        r#"---- MODULE ImplDom ----
EXTENDS Naturals
VARIABLES a, b
\* @domain a SplitConcept
\* @domain b SplitConcept
Abs == INSTANCE AbsDom WITH v <- a
Init == a = 0 /\ b = 0
Next == a < 1 /\ a' = a + 1 /\ b' = b
vars == <<a, b>>
Spec == Init /\ [][Next]_vars
RefinesAbs == Abs!Spec
====
"#,
    )
    .unwrap();
    fs::write(&cfg, "SPECIFICATION Spec\nPROPERTY RefinesAbs\n").unwrap();

    let out = run_in(&dir, &["-deadlock", "--tlcrs-check-refinement"], &cfg, &imp);
    let _ = fs::remove_dir_all(&dir);

    assert_eq!(out.status.code(), Some(0), "{}", stderr_str(&out));
    let js = stdout_str(&out);
    assert!(js.contains("\"ONTOLOGY_DOMAIN_DRIFT\""), "{js}");
    assert!(js.contains("\"kind\":\"dropped_concept\""), "{js}");
    assert!(js.contains("\"concept\":\"DroppedConcept\""), "{js}");
    assert!(js.contains("\"kind\":\"split_concept\""), "{js}");
    assert!(js.contains("\"concept\":\"SplitConcept\""), "{js}");
}

#[test]
fn refinement_blocks_mitigation_under_constraints_detects_vacuity_and_fails_broken_refinement() {
    let dir = temp_dir("guards");
    let (imp, _cfg) = write_clean_pair(&dir);
    let cfg_con = dir.join("Constrained.cfg");
    fs::write(
        &cfg_con,
        "SPECIFICATION Spec\nINVARIANT Safe\nPROPERTY RefinesAbs\nCONSTRAINT Safe\n",
    )
    .unwrap();
    let o_con = run_in(&dir, &["--tlcrs-check-refinement"], &cfg_con, &imp);
    assert_eq!(o_con.status.code(), Some(0), "{}", stdout_str(&o_con));
    let jc = stdout_str(&o_con);
    assert!(jc.contains("\"proof\":false"), "{jc}");
    assert!(jc.contains("\"constraints_active\":true"), "{jc}");
    assert!(jc.contains("\"status\":\"MITIGATION_UNVERIFIED\""), "{jc}");
    assert!(jc.contains("\"reason\":\"constraints_active\""), "{jc}");

    let vac_tla = dir.join("VacRef.tla");
    let vac_cfg = dir.join("VacRef.cfg");
    fs::write(
        &vac_tla,
        r#"---- MODULE VacRef ----
EXTENDS Naturals
VARIABLE x
\* @mitigates VacInv FakeHazard
Init == x = 0
Next == x < 1 /\ x' = x + 1
vars == <<x>>
Spec == Init /\ [][Next]_vars
VacInv == (x = 99) => (x = 100)
AlwaysSafe == [](x <= 1)
====
"#,
    )
    .unwrap();
    fs::write(
        &vac_cfg,
        "SPECIFICATION Spec\nINVARIANT VacInv\nPROPERTY AlwaysSafe\n",
    )
    .unwrap();
    let o_vac = run_in(
        &dir,
        &["-deadlock", "--tlcrs-check-refinement"],
        &vac_cfg,
        &vac_tla,
    );
    assert_eq!(o_vac.status.code(), Some(5), "{}", stdout_str(&o_vac));
    let jv = stdout_str(&o_vac);
    assert!(jv.contains("\"verdict\":\"REFINEMENT_VACUOUS\""), "{jv}");
    assert!(jv.contains("\"vacuity_count\":1"), "{jv}");
    assert!(jv.contains("\"status\":\"MITIGATION_UNVERIFIED\""), "{jv}");

    let bad_tla = dir.join("BadRef.tla");
    let bad_cfg = dir.join("BadRef.cfg");
    fs::write(
        &bad_tla,
        r#"---- MODULE BadRef ----
EXTENDS Naturals
VARIABLE x
Abs == INSTANCE AbsCounter WITH v <- x
Init == x = 0
Jump == x = 0 /\ x' = 2
Next == Jump
vars == <<x>>
Spec == Init /\ [][Next]_vars
RefinesAbs == Abs!Spec
====
"#,
    )
    .unwrap();
    fs::write(&bad_cfg, "SPECIFICATION Spec\nPROPERTY RefinesAbs\n").unwrap();
    let o_bad = run_in(&dir, &["--tlcrs-check-refinement"], &bad_cfg, &bad_tla);
    let _ = fs::remove_dir_all(&dir);

    assert_eq!(o_bad.status.code(), Some(9), "{}", stdout_str(&o_bad));
    let jb = stdout_str(&o_bad);
    assert!(jb.contains("\"verdict\":\"REFINEMENT_FAILED\""), "{jb}");
    assert!(jb.contains("\"refinement_ok\":false"), "{jb}");
}

#[test]
fn standard_llm_and_trace_json_emit_mitigation_verified_only_when_exhaustive_and_unconstrained() {
    let dir = temp_dir("llmmit");
    let tla = dir.join("MitSpec.tla");
    let cfg_ok = dir.join("MitOk.cfg");
    let cfg_con = dir.join("MitCon.cfg");
    let trace_ok = dir.join("ok.json");
    let trace_con = dir.join("con.json");
    fs::write(
        &tla,
        r#"---- MODULE MitSpec ----
EXTENDS Naturals
VARIABLE x
\* @mitigates Safe Overflow
Init == x = 0
Inc == x < 2 /\ x' = x + 1
Reset == x > 0 /\ x' = 0
Next == Inc \/ Reset
Safe == x <= 2
====
"#,
    )
    .unwrap();
    fs::write(&cfg_ok, "INIT Init\nNEXT Next\nINVARIANT Safe\n").unwrap();
    fs::write(
        &cfg_con,
        "INIT Init\nNEXT Next\nINVARIANT Safe\nCONSTRAINT Safe\n",
    )
    .unwrap();

    let o_ok = run_in(
        &dir,
        &[
            "-deadlock",
            "--tlcrs-llm=stdout",
            &format!("--tlcrs-trace-json={}", trace_ok.display()),
        ],
        &cfg_ok,
        &tla,
    );
    let o_con = run_in(
        &dir,
        &[
            "-deadlock",
            "--tlcrs-llm=stdout",
            &format!("--tlcrs-trace-json={}", trace_con.display()),
        ],
        &cfg_con,
        &tla,
    );
    let tj_ok = fs::read_to_string(&trace_ok).unwrap_or_default();
    let tj_con = fs::read_to_string(&trace_con).unwrap_or_default();
    let _ = fs::remove_dir_all(&dir);

    assert_eq!(o_ok.status.code(), Some(0), "{}", stderr_str(&o_ok));
    assert_eq!(o_con.status.code(), Some(0), "{}", stderr_str(&o_con));
    assert!(
        stdout_str(&o_ok).contains("MITIGATION_VERIFIED\tSafe\tOverflow"),
        "{}",
        stdout_str(&o_ok)
    );
    assert!(tj_ok.contains("\"mitigations_verified\""), "{tj_ok}");
    assert!(
        !stdout_str(&o_con).contains("MITIGATION_VERIFIED"),
        "{}",
        stdout_str(&o_con)
    );
    assert!(!tj_con.contains("\"mitigations_verified\""), "{tj_con}");
}

#[test]
fn mcp_exposes_wave4_and_wave5_tools_under_readonly_confinement() {
    let dir = temp_dir("mcp");
    let (imp, cfg) = write_clean_pair(&dir);
    let sym_tla = dir.join("SymTiny.tla");
    let sym_cfg = dir.join("SymTiny.cfg");
    fs::write(
        &sym_tla,
        "---- MODULE SymTiny ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x < 2 /\\ x' = x + 1\nInv == x <= 2\n====\n",
    )
    .unwrap();
    fs::write(&sym_cfg, "INIT Init\nNEXT Next\nINVARIANT Inv\n").unwrap();

    let mut child = Command::new(bin())
        .args([
            "--tlcrs-mcp",
            "--tlcrs-mcp-mode=readonly",
            "--tlcrs-mcp-root",
            &dir.display().to_string(),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut call = |req: &str| -> String {
        writeln!(stdin, "{req}").unwrap();
        stdin.flush().unwrap();
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        line
    };

    let list = call("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\"}");
    for tool in [
        "tlcrs_sany_check",
        "tlcrs_spec_audit",
        "tlcrs_ontology_check",
        "tlcrs_pcal_translate",
        "tlcrs_check_run",
        "tlcrs_runs_query",
        "tlcrs_runs_control",
        "tlcrs_blueprint",
        "tlcrs_witness",
        "tlcrs_check_refinement",
        "tlcrs_inductive_check",
        "tlcrs_symbolic_check",
        "check_vacuity",
    ] {
        assert!(list.contains(tool), "missing {tool}: {list}");
    }

    let bp = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_blueprint\",\"arguments\":{{\"spec\":\"{}\",\"config\":\"{}\"}}}}}}",
        json_path(&imp),
        json_path(&cfg)
    ));
    assert!(bp.contains("\"isError\":false"), "{bp}");
    assert!(bp.contains("tlcrs.blueprint.v1"), "{bp}");

    let wit = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_witness\",\"arguments\":{{\"spec\":\"{}\",\"config\":\"{}\",\"waypoints\":[\"Safe\"]}}}}}}",
        json_path(&imp),
        json_path(&cfg)
    ));
    assert!(wit.contains("\"isError\":false"), "{wit}");
    assert!(wit.contains("WITNESS_FOUND"), "{wit}");

    let rf = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_check_refinement\",\"arguments\":{{\"spec\":\"{}\",\"config\":\"{}\"}}}}}}",
        json_path(&imp),
        json_path(&cfg)
    ));
    assert!(rf.contains("\"isError\":false"), "{rf}");
    assert!(rf.contains("REFINEMENT_OK"), "{rf}");
    assert!(rf.contains("MITIGATION_VERIFIED"), "{rf}");

    let ind_ro = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":5,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_inductive_check\",\"arguments\":{{\"spec\":\"{}\",\"config\":\"{}\",\"smt_out\":\"x.smt2\"}}}}}}",
        json_path(&sym_tla),
        json_path(&sym_cfg)
    ));
    assert!(ind_ro.contains("\"error\""), "{ind_ro}");

    let ind_ok = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":6,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_inductive_check\",\"arguments\":{{\"spec\":\"{}\",\"config\":\"{}\"}}}}}}",
        json_path(&sym_tla),
        json_path(&sym_cfg)
    ));
    assert!(
        ind_ok.contains("\\\"tool\\\":\\\"tlcrs_inductive_check\\\""),
        "{ind_ok}"
    );
    assert!(ind_ok.contains("INDUCTIVE_PROVED"), "{ind_ok}");

    let sym = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_symbolic_check\",\"arguments\":{{\"spec\":\"{}\",\"config\":\"{}\",\"max_depth\":4}}}}}}",
        json_path(&sym_tla),
        json_path(&sym_cfg)
    ));
    assert!(
        sym.contains("\\\"tool\\\":\\\"tlcrs_symbolic_check\\\""),
        "{sym}"
    );

    let esc = call(
        "{\"jsonrpc\":\"2.0\",\"id\":8,\"method\":\"tools/call\",\"params\":{\"name\":\"tlcrs_blueprint\",\"arguments\":{\"spec\":\"../escape.tla\"}}}",
    );
    assert!(esc.contains("\"error\""), "{esc}");

    drop(stdin);
    let _ = child.wait();
    let _ = fs::remove_dir_all(&dir);
}
