use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_tlc-rs"))
}

fn temp_dir(label: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "tlcrs-ledger-ooo-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

fn run(dir: &PathBuf, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(bin())
        .current_dir(dir)
        .args(args)
        .env_remove("TLCRS_EXT")
        .output()
        .expect("run tlc-rs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn multi_hop_ledger_ooo_passes_in_ext_and_fails_closed_in_classic() {
    let dir = temp_dir("main");
    let tla = r#"---- MODULE LedgerOOO ----
EXTENDS Integers
VARIABLES balance, fee, net, txCount, status
vars == <<balance, fee, net, txCount, status>>

Init ==
    /\ balance = 100
    /\ fee = 0
    /\ net = 100
    /\ txCount = 0
    /\ status = "open"

Settle ==
    /\ status = "open"
    /\ txCount < 3
    /\ net' >= 0
    /\ fee' <= balance
    /\ balance' < balance
    /\ net' = balance' - fee'
    /\ fee' = 5
    /\ balance' = balance - 20
    /\ txCount' = txCount + 1
    /\ status' = IF txCount' = 3 THEN "closed" ELSE "open"

Hold ==
    /\ status = "closed"
    /\ UNCHANGED vars

Next == Settle \/ Hold
Inv == balance >= 0 /\ net >= 0 /\ txCount <= 3
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\n";
    fs::write(dir.join("LedgerOOO.tla"), tla).expect("write tla");
    fs::write(dir.join("LedgerOOO.cfg"), cfg).expect("write cfg");

    let (c_code, _, _) = run(
        &dir,
        &[
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
            "-workers",
            "1",
            "-config",
            "LedgerOOO.cfg",
            "LedgerOOO.tla",
        ],
    );
    assert_eq!(c_code, 75);

    let (e_code, e_out, e_err) = run(
        &dir,
        &[
            "--tlcrs-ext",
            "-workers",
            "1",
            "-config",
            "LedgerOOO.cfg",
            "LedgerOOO.tla",
        ],
    );
    assert_eq!(e_code, 0, "stdout={e_out}\nstderr={e_err}");
    assert!(e_out.contains("4 distinct states found"), "{e_out}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn cyclic_and_side_effect_actions_remain_fail_closed() {
    let dir = temp_dir("guards");
    let cyclic = "---- MODULE Cyclic ----\nEXTENDS Integers\nVARIABLES x, y\nInit == x = 0 /\\ y = 0\nNext == x' = y' /\\ y' = x'\n====\n";
    let side_fx = "---- MODULE SideFx ----\nEXTENDS Integers, TLC\nVARIABLE x\nInit == x = 0\nNext == PrintT(x') /\\ x' = 1\n====\n";
    fs::write(dir.join("Cyclic.tla"), cyclic).expect("write cyclic");
    fs::write(dir.join("Cyclic.cfg"), "INIT Init\nNEXT Next\n").expect("write cfg");
    fs::write(dir.join("SideFx.tla"), side_fx).expect("write side_fx");
    fs::write(dir.join("SideFx.cfg"), "INIT Init\nNEXT Next\n").expect("write cfg");

    let (cyc_code, _, _) = run(
        &dir,
        &[
            "--tlcrs-ext",
            "-workers",
            "1",
            "-config",
            "Cyclic.cfg",
            "Cyclic.tla",
        ],
    );
    assert_eq!(cyc_code, 75);

    let (fx_code, _, _) = run(
        &dir,
        &[
            "--tlcrs-ext",
            "-workers",
            "1",
            "-config",
            "SideFx.cfg",
            "SideFx.tla",
        ],
    );
    assert_eq!(fx_code, 75);

    let _ = fs::remove_dir_all(&dir);
}
