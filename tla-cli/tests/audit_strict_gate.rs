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
        "tlcrs-audit-strict-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

fn run(dir: &PathBuf, args: &[&str], env: &[(&str, &str)]) -> (i32, String, String) {
    let mut cmd = Command::new(bin());
    cmd.current_dir(dir)
        .args(args)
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

#[test]
fn weak_spec_passes_classic_and_is_refused_by_audit_strict() {
    let dir = temp_dir("weak");
    fs::write(
        dir.join("Weak.tla"),
        "---- MODULE Weak ----\nEXTENDS Naturals\nVARIABLES x, orphan\nInit == x = 0 /\\ orphan = 0\nNext == x' = 1 - x /\\ orphan' = orphan\nInv == TRUE\n====\n",
    )
    .expect("write tla");
    fs::write(
        dir.join("Weak.cfg"),
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write cfg");

    let (classic_code, classic_out, _) = run(
        &dir,
        &["-workers", "1", "-config", "Weak.cfg", "Weak.tla"],
        &[],
    );
    assert_eq!(classic_code, 0, "{classic_out}");
    assert!(
        classic_out.contains("Model checking completed. No error has been found."),
        "{classic_out}"
    );

    let (strict_code, strict_out, _) = run(
        &dir,
        &[
            "--tlcrs-audit-strict",
            "--tlcrs-llm=stdout",
            "-workers",
            "1",
            "-config",
            "Weak.cfg",
            "Weak.tla",
        ],
        &[],
    );
    assert_eq!(strict_code, 5, "{strict_out}");
    assert!(strict_out.contains("QUALITY_WEAK"), "{strict_out}");
    assert!(
        !strict_out.contains("Model checking completed"),
        "{strict_out}"
    );
    assert!(!strict_out.contains("Finished"), "{strict_out}");

    let (json_code, json_out, _) = run(
        &dir,
        &[
            "--tlcrs-audit-strict",
            "--tlcrs-trace-json=stdout",
            "-workers",
            "1",
            "-config",
            "Weak.cfg",
            "Weak.tla",
        ],
        &[],
    );
    assert_eq!(json_code, 5, "{json_out}");
    assert!(
        json_out.contains("\"verdict\":\"QUALITY_WEAK\""),
        "{json_out}"
    );
    assert!(json_out.contains("\"proof\":false"), "{json_out}");

    let (env_code, env_out, _) = run(
        &dir,
        &["-workers", "1", "-config", "Weak.cfg", "Weak.tla"],
        &[("TLCRS_AUDIT_STRICT", "1")],
    );
    assert_eq!(env_code, 5, "{env_out}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn strong_spec_passes_audit_strict_and_pairs_with_machine_closure() {
    let dir = temp_dir("strong");
    fs::write(
        dir.join("Strong.tla"),
        "---- MODULE Strong ----\nEXTENDS Naturals\nCONSTANTS Accounts, TotalFunds\nVARIABLES status, escrow, paid, failed\nvars == <<status, escrow, paid, failed>>\nInit == status = [a \\in Accounts |-> \"held\"] /\\ escrow = TotalFunds /\\ paid = 0 /\\ failed = {}\nRelease(a) == status[a] = \"held\" /\\ escrow > 0 /\\ status' = [status EXCEPT ![a] = \"released\"] /\\ escrow' = escrow - 1 /\\ paid' = paid + 1 /\\ UNCHANGED failed\nRefund(a) == status[a] = \"held\" /\\ escrow > 0 /\\ status' = [status EXCEPT ![a] = \"refunded\"] /\\ failed' = failed \\cup {a} /\\ UNCHANGED <<escrow, paid>>\nRetry(a) == a \\in failed /\\ status[a] = \"refunded\" /\\ status' = [status EXCEPT ![a] = \"held\"] /\\ failed' = failed \\ {a} /\\ UNCHANGED <<escrow, paid>>\nNext == (\\E a \\in Accounts : Release(a) \\/ Refund(a) \\/ Retry(a)) \\/ ((\\A a \\in Accounts : status[a] = \"released\") /\\ UNCHANGED vars)\nUnclosed == Init /\\ [][Next]_vars /\\ <>(escrow = 99)\nInv == escrow + paid = TotalFunds /\\ ((failed = {}) \\/ (\\E a \\in failed : status[a] = \"refunded\"))\n====\n",
    )
    .expect("write tla");
    fs::write(
        dir.join("Strong.cfg"),
        "CONSTANTS Accounts = {a1, a2}\nTotalFunds = 2\nINIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write cfg");
    fs::write(
        dir.join("Unclosed.cfg"),
        "CONSTANTS Accounts = {a1, a2}\nTotalFunds = 2\nSPECIFICATION Unclosed\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write unclosed cfg");

    let (ok_code, ok_out, _) = run(
        &dir,
        &[
            "--tlcrs-audit-strict",
            "-workers",
            "1",
            "-config",
            "Strong.cfg",
            "Strong.tla",
        ],
        &[],
    );
    assert_eq!(ok_code, 0, "{ok_out}");
    assert!(
        ok_out.contains("Model checking completed. No error has been found."),
        "{ok_out}"
    );

    let (mc_code, mc_out, _) = run(
        &dir,
        &[
            "--tlcrs-audit-strict",
            "--tlcrs-check-machine-closure",
            "-workers",
            "1",
            "-config",
            "Unclosed.cfg",
            "Strong.tla",
        ],
        &[],
    );
    assert_eq!(mc_code, 13, "{mc_out}");

    let _ = fs::remove_dir_all(&dir);
}
