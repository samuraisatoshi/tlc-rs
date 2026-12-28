use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static SEQ: AtomicU64 = AtomicU64::new(0);

#[test]
fn tlc_rs_ext_reports_big_rational_backend_tag_in_trace_json() {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("tlcrs-ext-seal-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    fs::write(
        dir.join("ExactQ.tla"),
        "---- MODULE ExactQ ----\nEXTENDS Reals\nVARIABLE x\nInit == x = 1\nNext == x' = x\nInv == (x / 3) + (x / 6) = x / 2\n====\n",
    )
    .expect("write tla");
    fs::write(
        dir.join("ExactQ.cfg"),
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write cfg");

    let bin = PathBuf::from(env!("CARGO_BIN_EXE_tlc-rs-ext"));
    let out = Command::new(bin)
        .current_dir(&dir)
        .args([
            "--tlcrs-ext",
            "--tlcrs-trace-json=stdout",
            "-workers",
            "1",
            "-config",
            "ExactQ.cfg",
            "ExactQ.tla",
        ])
        .output()
        .expect("run tlc-rs-ext");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(0),
        "stdout={stdout}\nstderr={stderr}"
    );
    assert!(stdout.contains("\"3b_big_rational\""), "{stdout}");
    assert!(!stdout.contains("3b_core_i128"), "{stdout}");

    let _ = fs::remove_dir_all(&dir);
}
