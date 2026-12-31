use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

fn tlc_rs() -> Command {
    Command::new(env!("CARGO_BIN_EXE_tlc-rs"))
}

fn temp_dir(tag: &str) -> std::path::PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("tlcrs-4f-{tag}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write_case(dir: &Path, name: &str, tla: &str, cfg: &str) {
    fs::write(dir.join(format!("{name}.tla")), tla).expect("write tla");
    fs::write(dir.join(format!("{name}.cfg")), cfg).expect("write cfg");
}

fn run_case(dir: &Path, name: &str, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut cmd = tlc_rs();
    cmd.current_dir(dir);
    cmd.args(args);
    cmd.arg(format!("{name}.tla"));
    for &(k, v) in envs {
        cmd.env(k, v);
    }
    cmd.output().expect("run tlc-rs")
}

fn extract_distinct_states(stdout: &str) -> Option<u64> {
    for line in stdout.lines() {
        if line.contains("distinct states found") {
            if let Some((_, rest)) = line.split_once("generated,") {
                return rest.split_whitespace().next()?.parse().ok();
            }
        }
    }
    None
}

fn extract_flat_states(stderr: &str) -> Option<u64> {
    for line in stderr.lines() {
        if line.starts_with("tlc-rs engine:") {
            for part in line.split_whitespace() {
                if let Some(n) = part.strip_prefix("flat-states=") {
                    return n.trim_end_matches(',').parse().ok();
                }
            }
        }
    }
    None
}

#[test]
fn symbolic_k_induction_and_bmc_and_ic3_pdr() {
    let dir = temp_dir("sym-core");
    let kind_tla = r#"---- MODULE KindPipe ----
EXTENDS Integers
VARIABLES x, y
Init == x = 0 /\ y = 0
Next == x' = (IF x = 0 THEN 1 ELSE 0) /\ y' = x
Inv == x + y <= 1
===="#;
    let kind_cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n";
    write_case(&dir, "KindPipe", kind_tla, kind_cfg);
    let out = run_case(
        &dir,
        "KindPipe",
        &[
            "--tlcrs-engine=symbolic",
            "--tlcrs-symbolic-depth=4",
            "--tlcrs-llm",
        ],
        &[],
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "stdout={stdout}");
    assert!(stdout.contains("SYMBOLIC_PROVED"), "stdout={stdout}");
    assert!(stdout.contains("proof=yes"), "stdout={stdout}");
    assert!(stdout.contains("k_induction"), "stdout={stdout}");

    let bmc_tla = r#"---- MODULE BmcBug ----
EXTENDS Integers
VARIABLES x, y
Init == x = 0 /\ y = 0
Next == x' = x + 1 /\ y' = y + 2
Inv == x < 3
===="#;
    let bmc_cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n";
    write_case(&dir, "BmcBug", bmc_tla, bmc_cfg);
    let out_bmc = run_case(
        &dir,
        "BmcBug",
        &[
            "--tlcrs-engine=symbolic",
            "--tlcrs-symbolic-depth=6",
            "--tlcrs-trace-json=stdout",
            "--tlcrs-llm=off",
        ],
        &[],
    );
    let bmc_stdout = String::from_utf8_lossy(&out_bmc.stdout);
    assert_eq!(out_bmc.status.code(), Some(12), "stdout={bmc_stdout}");
    assert!(
        bmc_stdout.contains("SYMBOLIC_REFUTED"),
        "stdout={bmc_stdout}"
    );
    assert!(
        bmc_stdout.contains("\"method\":\"bmc\""),
        "stdout={bmc_stdout}"
    );
    assert!(
        bmc_stdout.contains("\"proof\":false"),
        "stdout={bmc_stdout}"
    );
    assert!(
        bmc_stdout.contains("\"total_steps\":4"),
        "stdout={bmc_stdout}"
    );

    let pdr_tla = r#"---- MODULE PdrNonInd ----
EXTENDS Integers
VARIABLES x, y
Init == x = 0 /\ y = 0
Next == x' = x + y /\ y' = y + 1
Inv == x >= 0
===="#;
    let pdr_cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n";
    write_case(&dir, "PdrNonInd", pdr_tla, pdr_cfg);
    let out_pdr = run_case(
        &dir,
        "PdrNonInd",
        &[
            "--tlcrs-engine=symbolic",
            "--tlcrs-symbolic-depth=3",
            "--tlcrs-llm",
        ],
        &[],
    );
    let pdr_stdout = String::from_utf8_lossy(&out_pdr.stdout);
    assert_eq!(out_pdr.status.code(), Some(0), "stdout={pdr_stdout}");
    assert!(
        pdr_stdout.contains("SYMBOLIC_PROVED"),
        "stdout={pdr_stdout}"
    );
    assert!(pdr_stdout.contains("ic3_pdr"), "stdout={pdr_stdout}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn symbolic_dbm_and_opaque_and_differential_bfs() {
    let dir = temp_dir("sym-dbm");
    let safe_tla = r#"---- MODULE ClockSafe ----
EXTENDS Integers
VARIABLES c1, c2
Init == c1 = 0 /\ c2 = 0
Tick == c1' = c1 + 1 /\ c2' = c2 + 1
Reset == c1 >= 3 /\ c1' = 0 /\ c2' = 0
Next == Tick \/ Reset
Inv == c1 - c2 <= 0
===="#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n";
    write_case(&dir, "ClockSafe", safe_tla, cfg);
    let out_safe = run_case(
        &dir,
        "ClockSafe",
        &["--tlcrs-engine=symbolic", "--tlcrs-llm"],
        &[],
    );
    let safe_stdout = String::from_utf8_lossy(&out_safe.stdout);
    assert_eq!(out_safe.status.code(), Some(0), "stdout={safe_stdout}");
    assert!(safe_stdout.contains("clock_dbm"), "stdout={safe_stdout}");
    assert!(safe_stdout.contains("proof=yes"), "stdout={safe_stdout}");

    let bad_tla = r#"---- MODULE ClockBad ----
EXTENDS Integers
VARIABLES c1, c2
Init == c1 = 0 /\ c2 = 0
Next == c1' = c1 + 1 /\ c2' = c2 + 1
Inv == c1 <= 2
===="#;
    write_case(&dir, "ClockBad", bad_tla, cfg);
    let out_bad = run_case(
        &dir,
        "ClockBad",
        &["--tlcrs-engine=symbolic", "--tlcrs-llm"],
        &[],
    );
    let bad_stdout = String::from_utf8_lossy(&out_bad.stdout);
    assert_eq!(out_bad.status.code(), Some(12), "stdout={bad_stdout}");
    assert!(bad_stdout.contains("clock_dbm"), "stdout={bad_stdout}");
    assert!(
        bad_stdout.contains("SYMBOLIC_REFUTED"),
        "stdout={bad_stdout}"
    );

    let opaque_tla = r#"---- MODULE OpaqueSym ----
EXTENDS Sequences, Naturals
VARIABLE s
Init == s = <<1>>
Next == s' = Append(s, 1)
Inv == Len(s) >= 1
===="#;
    write_case(&dir, "OpaqueSym", opaque_tla, cfg);
    let out_op = run_case(
        &dir,
        "OpaqueSym",
        &["--tlcrs-engine=symbolic", "--tlcrs-llm"],
        &[],
    );
    let op_stdout = String::from_utf8_lossy(&out_op.stdout);
    assert_eq!(out_op.status.code(), Some(7), "stdout={op_stdout}");
    assert!(
        op_stdout.contains("SYMBOLIC_INCONCLUSIVE"),
        "stdout={op_stdout}"
    );
    assert!(op_stdout.contains("proof=no"), "stdout={op_stdout}");

    let finite_tla = r#"---- MODULE DiffBfs ----
EXTENDS Integers
VARIABLE x
Init == x = 0
Next == IF x < 3 THEN x' = x + 1 ELSE x' = x
InvOk == x <= 3
InvBad == x < 3
===="#;
    let ok_cfg = "INIT Init\nNEXT Next\nINVARIANT InvOk\nCHECK_DEADLOCK FALSE\n";
    let bad_cfg = "INIT Init\nNEXT Next\nINVARIANT InvBad\nCHECK_DEADLOCK FALSE\n";
    write_case(&dir, "DiffBfs", finite_tla, ok_cfg);
    let bfs_ok = run_case(&dir, "DiffBfs", &["-config", "DiffBfs.cfg"], &[]);
    let sym_ok = run_case(
        &dir,
        "DiffBfs",
        &["-config", "DiffBfs.cfg", "--tlcrs-engine=symbolic"],
        &[],
    );
    assert_eq!(bfs_ok.status.code(), Some(0));
    assert_eq!(sym_ok.status.code(), Some(0));

    fs::write(dir.join("DiffBfsBad.cfg"), bad_cfg).expect("write bad cfg");
    let bfs_bad = run_case(&dir, "DiffBfs", &["-config", "DiffBfsBad.cfg"], &[]);
    let sym_bad = run_case(
        &dir,
        "DiffBfs",
        &["-config", "DiffBfsBad.cfg", "--tlcrs-engine=symbolic"],
        &[],
    );
    assert_eq!(bfs_bad.status.code(), Some(12));
    assert_eq!(sym_bad.status.code(), Some(12));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn flat_jit_cdot_composition_and_classic_parity() {
    let dir = temp_dir("flat-cdot");
    let tla = r#"---- MODULE FlatCdot ----
EXTENDS Integers
VARIABLE x
Init == x = 0
Inc == x < 4 /\ x' = x + 1
Double == x' = x * 2
Step == (Inc \cdot Inc) \/ ((Inc \cdot Inc) \cdot Inc)
Reset == x >= 4 /\ x' = 0
Next == Step \/ Reset
TypeOk == x \in 0..6
===="#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT TypeOk\nCHECK_DEADLOCK FALSE\n";
    write_case(&dir, "FlatCdot", tla, cfg);

    let out_flat = run_case(&dir, "FlatCdot", &[], &[("TLCRS_ENGINE", "flat")]);
    let flat_stdout = String::from_utf8_lossy(&out_flat.stdout);
    let flat_stderr = String::from_utf8_lossy(&out_flat.stderr);
    assert_eq!(
        out_flat.status.code(),
        Some(0),
        "flat stdout={flat_stdout}\nstderr={flat_stderr}"
    );
    let flat_states = extract_distinct_states(&flat_stdout).expect("distinct states");
    let compiled = extract_flat_states(&flat_stderr).unwrap_or(0);
    assert!(
        compiled > 0,
        "expected flat states > 0, stderr={flat_stderr}"
    );

    let out_interp = run_case(&dir, "FlatCdot", &[], &[("TLCRS_ENGINE", "interp")]);
    let interp_stdout = String::from_utf8_lossy(&out_interp.stdout);
    assert_eq!(out_interp.status.code(), Some(0));
    assert_eq!(
        extract_distinct_states(&interp_stdout),
        Some(flat_states),
        "flat vs interp mismatch"
    );

    let out_classic = run_case(
        &dir,
        "FlatCdot",
        &["--tlcrs-ext=off"],
        &[("TLCRS_ENGINE", "interp")],
    );
    assert_eq!(out_classic.status.code(), Some(75));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn flat_jit_nested_conjunct_reorder_and_classic_parity() {
    let dir = temp_dir("flat-reorder");
    let tla = r#"---- MODULE FlatReorder ----
EXTENDS Integers
VARIABLES x, y
Init == x = 0 /\ y = 0
DisjBranch == (x' = y' /\ y' = 1) \/ (x' = 0 /\ y' = 0)
IfBranch == IF x = 0 THEN (x' = y' /\ y' = 2) ELSE (x' = 0 /\ y' = 0)
ExBranch == \E v \in {1, 2} : (x' = y' /\ y' = v)
Next == DisjBranch \/ IfBranch \/ ExBranch
TypeOk == x \in {0, 1, 2} /\ y \in {0, 1, 2} /\ x = y
===="#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT TypeOk\nCHECK_DEADLOCK FALSE\n";
    write_case(&dir, "FlatReorder", tla, cfg);

    let out_flat = run_case(&dir, "FlatReorder", &[], &[("TLCRS_ENGINE", "flat")]);
    let flat_stdout = String::from_utf8_lossy(&out_flat.stdout);
    let flat_stderr = String::from_utf8_lossy(&out_flat.stderr);
    assert_eq!(
        out_flat.status.code(),
        Some(0),
        "flat stdout={flat_stdout}\nstderr={flat_stderr}"
    );
    let flat_states = extract_distinct_states(&flat_stdout).expect("distinct states");
    let compiled = extract_flat_states(&flat_stderr).unwrap_or(0);
    assert!(
        compiled > 0,
        "expected flat states > 0, stderr={flat_stderr}"
    );

    let out_interp = run_case(&dir, "FlatReorder", &[], &[("TLCRS_ENGINE", "interp")]);
    let interp_stdout = String::from_utf8_lossy(&out_interp.stdout);
    assert_eq!(out_interp.status.code(), Some(0));
    assert_eq!(
        extract_distinct_states(&interp_stdout),
        Some(flat_states),
        "flat vs interp mismatch"
    );

    let out_classic = run_case(
        &dir,
        "FlatReorder",
        &["--tlcrs-ext=off"],
        &[("TLCRS_ENGINE", "interp")],
    );
    assert_eq!(out_classic.status.code(), Some(75));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn symbolic_option_rejections_and_mutual_exclusion() {
    let dir = temp_dir("sym-opts");
    let tla =
        "---- MODULE Opts ----\nVARIABLE x\nInit == x = 0\nNext == x' = x\nInv == x = 0\n====";
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n";
    write_case(&dir, "Opts", tla, cfg);

    let bad_eng = run_case(&dir, "Opts", &["--tlcrs-engine=turbo"], &[]);
    assert_eq!(bad_eng.status.code(), Some(1));

    let bad_combo = run_case(
        &dir,
        "Opts",
        &["--tlcrs-engine=symbolic", "--tlcrs-inductive"],
        &[],
    );
    assert_eq!(bad_combo.status.code(), Some(1));

    let bad_depth = run_case(
        &dir,
        "Opts",
        &["--tlcrs-engine=symbolic", "--tlcrs-symbolic-depth=99"],
        &[],
    );
    assert_eq!(bad_depth.status.code(), Some(1));

    let _ = fs::remove_dir_all(&dir);
}
