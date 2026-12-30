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
        "tlcrs-vacuity-cli-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

fn run(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> (i32, String, String) {
    let mut cmd = Command::new(bin());
    cmd.current_dir(dir)
        .args(args)
        .env_remove("TLCRS_CHECK_VACUITY")
        .env_remove("TLCRS_AUDIT")
        .env_remove("TLCRS_AUDIT_STRICT")
        .env_remove("TLCRS_CHECK_MACHINE_CLOSURE");
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("run tlc-rs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn write_vacuous_spec(dir: &Path) {
    fs::write(
        dir.join("Vac.tla"),
        "---- MODULE Vac ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = 1 - x\nInv == (x = 99) => (x > 100)\n====\n",
    )
    .expect("write tla");
    fs::write(
        dir.join("Vac.cfg"),
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write cfg");
}

#[test]
fn vacuity_default_off_and_explicit_off_emit_nothing() {
    let dir = temp_dir("off");
    write_vacuous_spec(&dir);

    let (code_def, out_def, err_def) = run(&dir, &["-config", "Vac.cfg", "Vac.tla"], &[]);
    assert_eq!(code_def, 0, "{out_def}\n{err_def}");
    assert!(!err_def.contains("VACUOUS_"), "{err_def}");

    let (code_off, out_off, err_off) = run(
        &dir,
        &["--tlcrs-check-vacuity=off", "-config", "Vac.cfg", "Vac.tla"],
        &[],
    );
    assert_eq!(code_off, 0, "{out_off}\n{err_off}");
    assert!(!err_off.contains("VACUOUS_"), "{err_off}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn vacuity_warn_and_strict_llm_and_json_contracts() {
    let dir = temp_dir("modes");
    write_vacuous_spec(&dir);

    let (warn_code, warn_out, warn_err) = run(
        &dir,
        &[
            "--tlcrs-check-vacuity=warn",
            "-config",
            "Vac.cfg",
            "Vac.tla",
        ],
        &[],
    );
    assert_eq!(warn_code, 0, "{warn_out}\n{warn_err}");
    assert!(
        warn_err.contains("Warning: [VACUOUS_INVARIANT_ANTECEDENT] Inv:"),
        "{warn_err}"
    );

    let (llm_code, llm_out, llm_err) = run(
        &dir,
        &[
            "--tlcrs-check-vacuity",
            "strict",
            "--tlcrs-llm=stdout",
            "-config",
            "Vac.cfg",
            "Vac.tla",
        ],
        &[],
    );
    assert_eq!(llm_code, 5, "{llm_out}\n{llm_err}");
    assert!(llm_out.contains("WHAT\tVACUITY_DETECTED"), "{llm_out}");
    assert!(llm_out.contains("proof=no"), "{llm_out}");
    assert!(
        llm_out.contains("VACUOUS_INVARIANT_ANTECEDENT"),
        "{llm_out}"
    );

    let (json_code, json_out, json_err) = run(
        &dir,
        &[
            "--tlcrs-check-vacuity=strict",
            "--tlcrs-trace-json=stdout",
            "-config",
            "Vac.cfg",
            "Vac.tla",
        ],
        &[],
    );
    assert_eq!(json_code, 5, "{json_out}\n{json_err}");
    assert!(
        json_out.contains("\"verdict\": \"VACUITY_DETECTED\""),
        "{json_out}"
    );
    assert!(json_out.contains("\"proof\": false"), "{json_out}");
    assert!(json_out.contains("\"exit\": 5"), "{json_out}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn vacuity_refuses_simulate_and_dfid_with_exit_2() {
    let dir = temp_dir("refuse");
    write_vacuous_spec(&dir);

    let (sim_code, _, sim_err) = run(
        &dir,
        &[
            "--tlcrs-check-vacuity=strict",
            "-simulate",
            "num=1",
            "-config",
            "Vac.cfg",
            "Vac.tla",
        ],
        &[],
    );
    assert_eq!(sim_code, 2, "{sim_err}");

    let (dfid_code, _, dfid_err) = run(
        &dir,
        &[
            "--tlcrs-check-vacuity=strict",
            "-dfid",
            "3",
            "-config",
            "Vac.cfg",
            "Vac.tla",
        ],
        &[],
    );
    assert_eq!(dfid_code, 2, "{dfid_err}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn vacuity_env_var_and_bare_flag_work() {
    let dir = temp_dir("env");
    write_vacuous_spec(&dir);

    let (env_code, env_out, env_err) = run(
        &dir,
        &["-config", "Vac.cfg", "Vac.tla"],
        &[("TLCRS_CHECK_VACUITY", "strict")],
    );
    assert_eq!(env_code, 5, "{env_out}\n{env_err}");
    assert!(
        env_err.contains("Error: [VACUOUS_INVARIANT_ANTECEDENT] Inv:"),
        "{env_err}"
    );

    let (bare_code, bare_out, bare_err) = run(&dir, &["--tlcrs-check-vacuity", "Vac.tla"], &[]);
    assert_eq!(bare_code, 0, "{bare_out}\n{bare_err}");
    assert!(
        bare_err.contains("Warning: [VACUOUS_INVARIANT_ANTECEDENT] Inv:"),
        "{bare_err}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn vacuity_refuses_recover_with_exit_2() {
    let dir = temp_dir("recover");
    write_vacuous_spec(&dir);
    let chk = dir.join("chk");
    let _ = fs::create_dir_all(&chk);
    let (code, _out, err) = run(
        &dir,
        &[
            "--tlcrs-check-vacuity=warn",
            "-recover",
            chk.to_str().expect("utf8 path"),
            "-config",
            "Vac.cfg",
            "Vac.tla",
        ],
        &[],
    );
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("-recover"), "{err}");
    let _ = fs::remove_dir_all(&dir);
}
