use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(prefix: &str) -> Self {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("tlcrs-ont-{prefix}-{}-{id}", std::process::id()));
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

fn tlc_rs_bin() -> &'static str {
    env!("CARGO_BIN_EXE_tlc-rs")
}

fn find_lean() -> Option<PathBuf> {
    if let Ok(output) = Command::new("which").arg("lean").output() {
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !text.is_empty() {
                return Some(PathBuf::from(text));
            }
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let elan = PathBuf::from(home).join(".elan").join("bin").join("lean");
        if elan.is_file() {
            return Some(elan);
        }
    }
    let fallback = Path::new("/opt/homebrew/bin/lean");
    fallback.is_file().then(|| fallback.to_path_buf())
}

#[test]
fn ontology_clean_refinement_emits_turtle_and_valid_lean4() {
    let dir = TempDir::new("clean");
    dir.write(
        "Abstract.tla",
        "---- MODULE Abstract ----\nEXTENDS Integers\nVARIABLE a\nInit == a = 0\nNext == a' = a\n====\n",
    );
    let impl_path = dir.write(
        "Impl.tla",
        "---- MODULE Impl ----\nEXTENDS Integers\nVARIABLE x\nAbs == INSTANCE Abstract WITH a <- x\nInit == x = 0\nNext == x' = 1 - x\nTypeOK == x \\in {0, 1}\n====\n",
    );
    let cfg_path = dir.write(
        "Impl.cfg",
        "INIT Init\nNEXT Next\nINVARIANT TypeOK\nCHECK_DEADLOCK FALSE\n",
    );
    let ttl_path = dir.0.join("out.ttl");
    let lean_path = dir.0.join("Impl.lean");

    let output = Command::new(tlc_rs_bin())
        .args([
            "--tlcrs-ontology",
            "--tlcrs-llm=stdout",
            "--tlcrs-ontology-turtle",
            ttl_path.to_str().unwrap(),
            "--tlcrs-ontology-lean",
            lean_path.to_str().unwrap(),
            "-config",
            cfg_path.to_str().unwrap(),
            impl_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout={stdout}\nstderr={stderr}"
    );
    assert!(stdout.contains("ONTOLOGY_OK"), "{stdout}");
    assert!(stdout.contains("proof=no"), "{stdout}");
    assert!(stdout.contains("BLAST\tx\t"), "{stdout}");

    let ttl = fs::read_to_string(&ttl_path).unwrap();
    assert!(ttl.contains("hasInvariant"), "{ttl}");
    assert!(ttl.contains("refines"), "{ttl}");
    assert!(ttl.contains("checksVariable"), "{ttl}");
    assert!(ttl.contains("Abstract"), "{ttl}");

    let lean = fs::read_to_string(&lean_path).unwrap();
    assert!(lean.contains("theorem safety_TypeOK"), "{lean}");
    assert!(lean.contains("RefinementTo_Abstract_Abs"), "{lean}");
    assert!(!lean.contains("sorry"), "{lean}");

    if let Some(lean_bin) = find_lean() {
        let lean_out = Command::new(lean_bin).arg(&lean_path).output().unwrap();
        let lean_err = String::from_utf8_lossy(&lean_out.stderr);
        assert!(lean_out.status.success(), "lean stderr={lean_err}\n{lean}");
        assert!(lean_err.is_empty(), "lean warnings={lean_err}");
    }
}

#[test]
fn ontology_detects_missing_refinement_disconnected_var_and_missing_inv() {
    let dir = TempDir::new("gaps");
    let spec_path = dir.write(
        "Standalone.tla",
        "---- MODULE Standalone ----\nEXTENDS Integers\nVARIABLES x, orphan\nInit == x = 0 /\\ orphan = 0\nNext == x' = 1 - x /\\ orphan' = orphan\nTypeOK == x \\in {0, 1}\n====\n",
    );
    let cfg_path = dir.write(
        "Standalone.cfg",
        "INIT Init\nNEXT Next\nINVARIANT TypeOK\nCHECK_DEADLOCK FALSE\n",
    );

    let output = Command::new(tlc_rs_bin())
        .args([
            "--tlcrs-ontology",
            "--tlcrs-trace-json=stdout",
            "-config",
            cfg_path.to_str().unwrap(),
            spec_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(6), "{stdout}");
    assert!(stdout.contains("\"verdict\":\"ONTOLOGY_GAPS\""), "{stdout}");
    assert!(stdout.contains("\"stage\":\"ontology\""), "{stdout}");
    assert!(stdout.contains("MISSING_REFINEMENT_EDGE"), "{stdout}");
    assert!(stdout.contains("DISCONNECTED_VARIABLE"), "{stdout}");

    let no_inv_cfg = dir.write("NoInv.cfg", "INIT Init\nNEXT Next\nCHECK_DEADLOCK FALSE\n");
    let no_inv_out = Command::new(tlc_rs_bin())
        .args([
            "--tlcrs-ontology",
            "--tlcrs-llm=stdout",
            "-config",
            no_inv_cfg.to_str().unwrap(),
            spec_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let no_inv_stdout = String::from_utf8_lossy(&no_inv_out.stdout);
    assert_eq!(no_inv_out.status.code(), Some(6), "{no_inv_stdout}");
    assert!(
        no_inv_stdout.contains("MISSING_INVARIANT_EDGE"),
        "{no_inv_stdout}"
    );
}

#[test]
fn classic_mode_is_unchanged_without_ontology_flag() {
    let dir = TempDir::new("classic");
    let spec_path = dir.write(
        "Classic.tla",
        "---- MODULE Classic ----\nEXTENDS Integers\nVARIABLE x\nInit == x = 0\nNext == x' = 1 - x\nTypeOK == x \\in {0, 1}\n====\n",
    );
    let cfg_path = dir.write(
        "Classic.cfg",
        "INIT Init\nNEXT Next\nINVARIANT TypeOK\nCHECK_DEADLOCK FALSE\n",
    );
    let output = Command::new(tlc_rs_bin())
        .args([
            "-config",
            cfg_path.to_str().unwrap(),
            spec_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(0), "{stdout}");
    assert!(
        stdout.contains("Model checking completed. No error has been found."),
        "{stdout}"
    );
}

#[test]
fn ontology_handles_let_instance_dup_inv_missing_inv_dual_stdout_and_same_path() {
    let dir = TempDir::new("edge");
    dir.write(
        "Abstract.tla",
        "---- MODULE Abstract ----\nEXTENDS Integers\nVARIABLE a\nInit == a = 0\nNext == a' = a\n====\n",
    );
    let impl_path = dir.write(
        "LetImpl.tla",
        "---- MODULE LetImpl ----\nEXTENDS Integers\nVARIABLE x\nInit == x = 0\nNext == x' = 1 - x\nUseAbs == LET A == INSTANCE Abstract WITH a <- x IN A!Init\nTypeOK == x \\in {0, 1}\n====\n",
    );
    let cfg_path = dir.write(
        "LetImpl.cfg",
        "INIT Init\nNEXT Next\nINVARIANT TypeOK\nINVARIANT TypeOK\nINVARIANT UndefinedOp\nCHECK_DEADLOCK FALSE\n",
    );
    let lean_path = dir.0.join("LetImpl.lean");

    let output = Command::new(tlc_rs_bin())
        .args([
            "--tlcrs-ontology",
            "--tlcrs-llm=stdout",
            "--tlcrs-trace-json=stdout",
            "--tlcrs-ontology-lean",
            lean_path.to_str().unwrap(),
            "-config",
            cfg_path.to_str().unwrap(),
            impl_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout={stdout}\nstderr={stderr}"
    );
    let trimmed = stdout.trim();
    assert!(
        trimmed.starts_with('{') && trimmed.ends_with('}'),
        "{stdout}"
    );
    assert!(trimmed.contains("\"lean_obligation_count\":4"), "{stdout}");
    assert!(!trimmed.contains("UndefinedOp"), "{stdout}");

    let lean = fs::read_to_string(&lean_path).unwrap();
    assert!(!lean.contains("inv_TypeOK_2"), "{lean}");
    assert!(!lean.contains("UndefinedOp"), "{lean}");
    assert!(lean.contains("RefinementTo_Abstract"), "{lean}");

    let same_path = dir.0.join("same.out");
    let same_out = Command::new(tlc_rs_bin())
        .args([
            "--tlcrs-ontology",
            "--tlcrs-ontology-turtle",
            same_path.to_str().unwrap(),
            "--tlcrs-ontology-lean",
            same_path.to_str().unwrap(),
            "-config",
            cfg_path.to_str().unwrap(),
            impl_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(same_out.status.code(), Some(1));
    assert!(!same_path.exists());
}
