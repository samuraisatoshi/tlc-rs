use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(prefix: &str) -> Self {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "tlcrs-ext-cli-{prefix}-{}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn write(&self, name: &str, body: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, body).unwrap();
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_tlc-rs")
}

#[test]
fn ext_binary_rejects_reals_without_ext_flag() {
    let dir = TempDir::new("classic");
    let spec = dir.write(
        "ClassicHalf.tla",
        "---- MODULE ClassicHalf ----\nEXTENDS Reals\nVARIABLE x\nInit == x = 1 / 2\nNext == UNCHANGED x\nInv == x = 1 / 2\n====\n",
    );
    let cfg = dir.write(
        "ClassicHalf.cfg",
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    );
    let out = Command::new(bin())
        .args([
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
            "-config",
            cfg.to_str().unwrap(),
            spec.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_ne!(out.status.code(), Some(0));
}

#[test]
fn ext_binary_handles_rationals_beyond_i128_and_emits_structured_outputs() {
    let dir = TempDir::new("big");
    let spec = dir.write(
        "BigReals.tla",
        r#"---- MODULE BigReals ----
EXTENDS Reals
VARIABLES k, x
Init == k = 0 /\ x = 1000
Next == (k < 5 /\ k' = k + 1 /\ x' = x * x) \/ (k = 5 /\ UNCHANGED <<k, x>>)
InvHalf == (1 / x) + (1 / x) = 2 / x
InvPos == x > 0 /\ x * 2 > x
InvReal == x \in Real /\ (1 / x) \in Real
InvCancel == ((1 / 3) * 3 = 1) /\ ((1 / 3) + (1 / 6) = 1 / 2)
====
"#,
    );
    let cfg = dir.write(
        "BigReals.cfg",
        "INIT Init\nNEXT Next\nINVARIANT InvHalf\nINVARIANT InvPos\nINVARIANT InvReal\nINVARIANT InvCancel\nCHECK_DEADLOCK FALSE\n",
    );

    let llm = Command::new(bin())
        .args([
            "--tlcrs-ext",
            "--tlcrs-llm=stdout",
            "-config",
            cfg.to_str().unwrap(),
            spec.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let llm_out = String::from_utf8_lossy(&llm.stdout);
    let llm_err = String::from_utf8_lossy(&llm.stderr);
    assert_eq!(
        llm.status.code(),
        Some(0),
        "stdout={llm_out}\nstderr={llm_err}"
    );
    assert!(llm_out.contains("WHAT\tVALID_EXHAUSTIVE"), "{llm_out}");

    let json = Command::new(bin())
        .args([
            "--tlcrs-ext",
            "--tlcrs-trace-json=stdout",
            "-config",
            cfg.to_str().unwrap(),
            spec.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let json_out = String::from_utf8_lossy(&json.stdout);
    let json_err = String::from_utf8_lossy(&json.stderr);
    assert_eq!(
        json.status.code(),
        Some(0),
        "stdout={json_out}\nstderr={json_err}"
    );
    assert!(
        json_out.contains("\"schema\": \"tlcrs.trace.v1\"")
            || json_out.contains("\"schema\":\"tlcrs.trace.v1\""),
        "{json_out}"
    );
    assert!(json_out.contains("VALID_EXHAUSTIVE"), "{json_out}");
}
