use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_tlc-rs"))
}

fn temp_dir(label: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "tlcrs-unified-p1-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

struct RunResult {
    code: i32,
    stdout: String,
    stderr: String,
}

fn run_tlc_rs(
    dir: &Path,
    spec: &str,
    cfg: &str,
    extra_args: &[&str],
    env: &[(&str, &str)],
) -> RunResult {
    let mut cmd = Command::new(bin());
    cmd.current_dir(dir).args(extra_args).args([
        "-workers", "1", "-fp", "0", "-seed", "1", "-config", cfg, spec,
    ]);
    cmd.env_remove("TLCRS_CHECK_MACHINE_CLOSURE");
    cmd.env_remove("TLCRS_EXT");
    cmd.env_remove("TLCRS_ENGINE");
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("run tlc-rs");
    RunResult {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn write_case(dir: &Path, name: &str, tla: &str, cfg: &str) {
    fs::write(dir.join(format!("{name}.tla")), tla).expect("write tla");
    fs::write(dir.join(format!("{name}.cfg")), cfg).expect("write cfg");
}

fn distinct_line(stdout: &str) -> Option<&str> {
    stdout.lines().find(|l| l.contains("distinct states found"))
}

#[test]
fn b1_ext_integers_runs_flat_reference() {
    let dir = temp_dir("b1-int-flat");
    let tla = "---- MODULE B1Int ----\nEXTENDS Integers\nVARIABLE x\nInit == x = 0\nNext == x' = (x + 1) % 4\nInv == x >= 0 /\\ x < 4\n====\n";
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n";
    write_case(&dir, "B1Int", tla, cfg);
    let r = run_tlc_rs(
        &dir,
        "B1Int.tla",
        "B1Int.cfg",
        &["--tlcrs-ext"],
        &[("TLCRS_ENGINE", "flat")],
    );
    assert_eq!(r.code, 0, "stdout:\n{}\nstderr:\n{}", r.stdout, r.stderr);
    assert!(
        r.stderr.contains("tlc-rs engine: flat-jit"),
        "stderr:\n{}",
        r.stderr
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn b1_ext_reals_refused_early_and_runs_interp() {
    let dir = temp_dir("b1-reals-auto");
    let tla = "---- MODULE B1Reals ----\nEXTENDS Reals\nVARIABLE x\nInit == x = 1 / 3\nNext == (x < 1 /\\ x' = x + 1 / 3) \\/ UNCHANGED x\nInv == x \\in Real\n====\n";
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n";
    write_case(&dir, "B1Reals", tla, cfg);
    let r = run_tlc_rs(
        &dir,
        "B1Reals.tla",
        "B1Reals.cfg",
        &["--tlcrs-ext"],
        &[("TLCRS_ENGINE", "auto")],
    );
    assert_eq!(r.code, 0, "stdout:\n{}\nstderr:\n{}", r.stdout, r.stderr);
    assert!(
        r.stderr.contains("Reals") || r.stderr.contains("RealValue"),
        "stderr:\n{}",
        r.stderr
    );
    assert!(
        r.stdout.contains("No error has been found."),
        "stdout:\n{}",
        r.stdout
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn b1_ext_i32_overflow_matches_interp() {
    let dir = temp_dir("b1-overflow");
    let tla = "---- MODULE B1Ovf ----\nEXTENDS Integers\nVARIABLE x\nInit == x = 2147483647\nNext == (x = 2147483647 /\\ x' = x + 1) \\/ UNCHANGED x\nInv == x >= 2147483647\n====\n";
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n";
    write_case(&dir, "B1Ovf", tla, cfg);
    let interp = run_tlc_rs(
        &dir,
        "B1Ovf.tla",
        "B1Ovf.cfg",
        &["--tlcrs-ext"],
        &[("TLCRS_ENGINE", "interp")],
    );
    let auto = run_tlc_rs(
        &dir,
        "B1Ovf.tla",
        "B1Ovf.cfg",
        &["--tlcrs-ext"],
        &[("TLCRS_ENGINE", "auto")],
    );
    assert_eq!(
        interp.code, auto.code,
        "interp:\n{}\nauto:\n{}",
        interp.stdout, auto.stdout
    );
    assert_eq!(
        distinct_line(&interp.stdout),
        distinct_line(&auto.stdout),
        "interp:\n{}\nauto:\n{}",
        interp.stdout,
        auto.stdout
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn b2_symmetry_non_mc_without_properties_fails() {
    let dir = temp_dir("b2-sym-non-mc");
    let tla = "---- MODULE B2NonMc ----\nEXTENDS Naturals, TLC\nCONSTANT Procs, Sentinel\nVARIABLE cur\nPerms == Permutations(Procs)\nInit == cur \\in Procs\nNext == cur' \\in Procs\nSpec == Init /\\ [][Next]_cur /\\ <>(cur = Sentinel)\n====\n";
    let cfg = "CONSTANTS\n  Procs = {p1, p2}\n  Sentinel = s0\nSYMMETRY Perms\nSPECIFICATION Spec\nCHECK_DEADLOCK FALSE\n";
    write_case(&dir, "B2NonMc", tla, cfg);
    let r = run_tlc_rs(
        &dir,
        "B2NonMc.tla",
        "B2NonMc.cfg",
        &["--tlcrs-ext", "--tlcrs-check-machine-closure"],
        &[("TLCRS_ENGINE", "interp")],
    );
    assert_eq!(r.code, 13, "stdout:\n{}\nstderr:\n{}", r.stdout, r.stderr);
    assert!(
        r.stdout.contains("Machine closure violated"),
        "stdout:\n{}",
        r.stdout
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn b2_symmetry_closed_parity_interp_and_flat() {
    let dir = temp_dir("b2-sym-closed");
    let tla = "---- MODULE B2Closed ----\nEXTENDS Naturals, TLC\nCONSTANT Procs\nVARIABLE cur\nPerms == Permutations(Procs)\nInit == cur \\in Procs\nStep == cur' \\in Procs /\\ cur' # cur\nSpec == Init /\\ [][Step]_cur /\\ WF_cur(Step)\n====\n";
    let cfg =
        "CONSTANTS\n  Procs = {p1, p2}\nSYMMETRY Perms\nSPECIFICATION Spec\nCHECK_DEADLOCK FALSE\n";
    write_case(&dir, "B2Closed", tla, cfg);
    let interp = run_tlc_rs(
        &dir,
        "B2Closed.tla",
        "B2Closed.cfg",
        &["--tlcrs-ext", "--tlcrs-check-machine-closure"],
        &[("TLCRS_ENGINE", "interp")],
    );
    let flat = run_tlc_rs(
        &dir,
        "B2Closed.tla",
        "B2Closed.cfg",
        &["--tlcrs-ext", "--tlcrs-check-machine-closure"],
        &[("TLCRS_ENGINE", "flat")],
    );
    assert_eq!(
        interp.code, 0,
        "stdout:\n{}\nstderr:\n{}",
        interp.stdout, interp.stderr
    );
    assert_eq!(
        flat.code, 0,
        "stdout:\n{}\nstderr:\n{}",
        flat.stdout, flat.stderr
    );
    assert_eq!(
        distinct_line(&interp.stdout),
        distinct_line(&flat.stdout),
        "interp:\n{}\nflat:\n{}",
        interp.stdout,
        flat.stdout
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn b3_machine_closure_accepts_ext_temporal_ops() {
    let dir = temp_dir("b3-mc-ext-ops");
    let tla = "---- MODULE B3Ext ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = 1 - x\nSpec == Init /\\ [][Next]_x /\\ ((x = 0) -+-> (x = 1))\n====\n";
    let cfg = "SPECIFICATION Spec\nCHECK_DEADLOCK FALSE\n";
    write_case(&dir, "B3Ext", tla, cfg);
    let r = run_tlc_rs(
        &dir,
        "B3Ext.tla",
        "B3Ext.cfg",
        &["--tlcrs-ext", "--tlcrs-check-machine-closure"],
        &[("TLCRS_ENGINE", "interp")],
    );
    assert_ne!(r.code, 255, "stdout:\n{}\nstderr:\n{}", r.stdout, r.stderr);
    assert!(
        !r.stdout.contains("TLC cannot handle the temporal formula"),
        "stdout:\n{}",
        r.stdout
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn h2_let_prefix_out_of_order_prime_matches_interp() {
    let dir = temp_dir("h2-let-ooo");
    let tla = "---- MODULE H2Let ----\nEXTENDS Integers\nVARIABLE x\nInit == x = 0\nNext == LET a == x' IN (a = 1) /\\ (x' = 1)\nInv == x \\in {0, 1}\n====\n";
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n";
    write_case(&dir, "H2Let", tla, cfg);
    let interp = run_tlc_rs(
        &dir,
        "H2Let.tla",
        "H2Let.cfg",
        &["--tlcrs-ext"],
        &[("TLCRS_ENGINE", "interp")],
    );
    let auto = run_tlc_rs(
        &dir,
        "H2Let.tla",
        "H2Let.cfg",
        &["--tlcrs-ext"],
        &[("TLCRS_ENGINE", "auto")],
    );
    assert_eq!(
        interp.code, 0,
        "stdout:\n{}\nstderr:\n{}",
        interp.stdout, interp.stderr
    );
    assert_eq!(
        auto.code, 0,
        "stdout:\n{}\nstderr:\n{}",
        auto.stdout, auto.stderr
    );
    assert_eq!(distinct_line(&interp.stdout), distinct_line(&auto.stdout));
    let _ = fs::remove_dir_all(&dir);
}
