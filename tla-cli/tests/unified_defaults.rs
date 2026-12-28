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
        "tlcrs-unified-defaults-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

fn run_clean(dir: &Path, args: &[&str]) -> (i32, String, String) {
    let mut cmd = Command::new(bin());
    cmd.current_dir(dir).args(args);
    for (k, _) in std::env::vars() {
        if k.starts_with("TLCRS_") {
            cmd.env_remove(k);
        }
    }
    let out = cmd.output().expect("run tlc-rs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn zero_flag_defaults_enable_flat_jit_1a_1b_3b_and_audit_warn() {
    let dir = temp_dir("all");
    fs::write(
        dir.join("Reorder.tla"),
        "---- MODULE Reorder ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x < 2 /\\ x' > x /\\ x' = x + 1\nInv == x \\in 0..2\n====\n",
    )
    .expect("write reorder");
    fs::write(
        dir.join("Reorder.cfg"),
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write reorder cfg");
    let (rc, out, err) = run_clean(
        &dir,
        &["-workers", "1", "-config", "Reorder.cfg", "Reorder.tla"],
    );
    assert_eq!(rc, 0, "stdout={out}\nstderr={err}");

    fs::write(
        dir.join("FlatOk.tla"),
        "---- MODULE FlatOk ----\nEXTENDS Integers\nVARIABLE x\nInit == x = 0\nNext == x' = 1 - x\nInv == x \\in {0, 1}\n====\n",
    )
    .expect("write flatok");
    fs::write(
        dir.join("FlatOk.cfg"),
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write flatok cfg");
    let (f_rc, f_out, f_err) = run_clean(
        &dir,
        &["-workers", "1", "-config", "FlatOk.cfg", "FlatOk.tla"],
    );
    assert_eq!(f_rc, 0, "stdout={f_out}\nstderr={f_err}");
    assert!(f_err.contains("tlc-rs engine: flat-jit"), "stderr={f_err}");

    let (c_rc, c_out, c_err) = run_clean(
        &dir,
        &[
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
            "-workers",
            "1",
            "-config",
            "Reorder.cfg",
            "Reorder.tla",
        ],
    );
    assert_eq!(c_rc, 75, "stdout={c_out}\nstderr={c_err}");

    fs::write(
        dir.join("Unclosed.tla"),
        "---- MODULE Unclosed ----\nEXTENDS Naturals\nVARIABLE x\nvars == <<x>>\nInit == x = 0\nNext == x < 1 /\\ x' = x + 1\nStep == x' = x + 1\nSpec == Init /\\ [][Next]_vars /\\ WF_vars(Step)\n====\n",
    )
    .expect("write unclosed");
    fs::write(
        dir.join("Unclosed.cfg"),
        "SPECIFICATION Spec\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write unclosed cfg");
    let (mc_rc, mc_out, mc_err) = run_clean(
        &dir,
        &["-workers", "1", "-config", "Unclosed.cfg", "Unclosed.tla"],
    );
    assert_eq!(mc_rc, 13, "stdout={mc_out}\nstderr={mc_err}");

    fs::write(
        dir.join("BigQ.tla"),
        "---- MODULE BigQ ----\nEXTENDS Reals\nVARIABLES k, x\nInit == k = 0 /\\ x = 1000\nNext == (k < 5 /\\ k' = k + 1 /\\ x' = x * x) \\/ (k = 5 /\\ UNCHANGED <<k, x>>)\nInv == (1 / x) + (1 / x) = 2 / x\n====\n",
    )
    .expect("write bigq");
    fs::write(
        dir.join("BigQ.cfg"),
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write bigq cfg");
    let (q_rc, q_out, q_err) =
        run_clean(&dir, &["-workers", "1", "-config", "BigQ.cfg", "BigQ.tla"]);
    assert_eq!(q_rc, 0, "stdout={q_out}\nstderr={q_err}");

    fs::write(
        dir.join("Weak.tla"),
        "---- MODULE Weak ----\nEXTENDS Naturals\nVARIABLES x, orphan\nInit == x = 0 /\\ orphan = 0\nNext == x' = x /\\ orphan' = orphan\nInv == TRUE\n====\n",
    )
    .expect("write weak");
    fs::write(
        dir.join("Weak.cfg"),
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write weak cfg");
    let (w_rc, w_out, w_err) =
        run_clean(&dir, &["-workers", "1", "-config", "Weak.cfg", "Weak.tla"]);
    assert_eq!(w_rc, 0, "stdout={w_out}\nstderr={w_err}");
    assert!(w_err.contains("Warning: static audit"), "stderr={w_err}");
    assert!(!w_out.contains("Warning: static audit"), "stdout={w_out}");

    let (nw_rc, _, nw_err) = run_clean(
        &dir,
        &[
            "-nowarning",
            "-workers",
            "1",
            "-config",
            "Weak.cfg",
            "Weak.tla",
        ],
    );
    assert_eq!(nw_rc, 0);
    assert!(!nw_err.contains("Warning: static audit"), "stderr={nw_err}");

    let (off_rc, _, off_err) = run_clean(
        &dir,
        &[
            "--tlcrs-audit=off",
            "-workers",
            "1",
            "-config",
            "Weak.cfg",
            "Weak.tla",
        ],
    );
    assert_eq!(off_rc, 0);
    assert!(
        !off_err.contains("Warning: static audit"),
        "stderr={off_err}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn default_on_machine_closure_auto_skips_dfid_and_simulate() {
    let dir = temp_dir("autoskip");
    fs::write(
        dir.join("Fair.tla"),
        "---- MODULE Fair ----\nEXTENDS Naturals\nVARIABLE x\nvars == <<x>>\nInit == x = 0\nNext == x' = 1 - x\nSpec == Init /\\ [][Next]_vars /\\ WF_vars(Next)\n====\n",
    )
    .expect("write fair");
    fs::write(dir.join("Fair.cfg"), "SPECIFICATION Spec\n").expect("write fair cfg");
    let (sim_rc, sim_out, sim_err) = run_clean(
        &dir,
        &[
            "-simulate",
            "num=2",
            "-workers",
            "1",
            "-config",
            "Fair.cfg",
            "Fair.tla",
        ],
    );
    assert_eq!(sim_rc, 0, "stdout={sim_out}\nstderr={sim_err}");
    assert!(
        sim_err.contains("skipping default machine-closure check"),
        "stderr={sim_err}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn implicit_mc_degrades_on_broken_wf_while_explicit_fails() {
    let dir = temp_dir("broken-wf");
    fs::write(
        dir.join("BrokenWf.tla"),
        "---- MODULE BrokenWf ----\nEXTENDS Naturals\nVARIABLES x, fd\nvars == <<x, fd>>\nInit == x = 0 /\\ fd = FALSE\nUpdateFd == fd' = ~fd\nStep == x' = 1 - x /\\ UpdateFd\nNext == Step\nSpec == Init /\\ [][Next]_vars /\\ WF_vars(x' = 1 - x)\nTypeOK == x \\in {0, 1} /\\ fd \\in BOOLEAN\n====\n",
    )
    .expect("write broken wf");
    fs::write(
        dir.join("BrokenWf.cfg"),
        "SPECIFICATION Spec\nINVARIANT TypeOK\n",
    )
    .expect("write broken wf cfg");

    let (def_rc, def_out, def_err) = run_clean(
        &dir,
        &["-workers", "1", "-config", "BrokenWf.cfg", "BrokenWf.tla"],
    );
    assert_eq!(def_rc, 0, "stdout={def_out}\nstderr={def_err}");
    assert!(
        def_err.contains("skipping default machine-closure check"),
        "stderr={def_err}"
    );

    let (exp_rc, exp_out, exp_err) = run_clean(
        &dir,
        &[
            "--tlcrs-check-machine-closure=on",
            "-workers",
            "1",
            "-config",
            "BrokenWf.cfg",
            "BrokenWf.tla",
        ],
    );
    assert_eq!(exp_rc, 151, "stdout={exp_out}\nstderr={exp_err}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn static_machine_closure_skips_subaction_and_catches_non_subaction() {
    let dir = temp_dir("static-mc");
    fs::write(
        dir.join("SubFair.tla"),
        "---- MODULE SubFair ----\nEXTENDS Naturals\nVARIABLE x\nvars == <<x>>\nInit == x = 0\nA == x' = 1 - x\nB == x' = x\nNext == A \\/ B\nSpec == Init /\\ [][Next]_vars /\\ WF_vars(A)\n====\n",
    )
    .expect("write subfair");
    fs::write(dir.join("SubFair.cfg"), "SPECIFICATION Spec\n").expect("write subfair cfg");
    let (s_rc, s_out, s_err) = run_clean(
        &dir,
        &["-workers", "1", "-config", "SubFair.cfg", "SubFair.tla"],
    );
    assert_eq!(s_rc, 0, "stdout={s_out}\nstderr={s_err}");
    assert!(s_err.contains("tlc-rs engine: flat-jit"), "stderr={s_err}");

    fs::write(
        dir.join("BadFair.tla"),
        "---- MODULE BadFair ----\nEXTENDS Naturals\nVARIABLE x\nvars == <<x>>\nInit == x = 0\nNext == x < 1 /\\ x' = x + 1\nSpec == Init /\\ [][Next]_vars /\\ WF_vars(x' = x + 2)\n====\n",
    )
    .expect("write badfair");
    fs::write(
        dir.join("BadFair.cfg"),
        "SPECIFICATION Spec\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write badfair cfg");
    let (b_rc, b_out, b_err) = run_clean(
        &dir,
        &["-workers", "1", "-config", "BadFair.cfg", "BadFair.tla"],
    );
    assert_eq!(b_rc, 13, "stdout={b_out}\nstderr={b_err}");

    let _ = fs::remove_dir_all(&dir);
}
