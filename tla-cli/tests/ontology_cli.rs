use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(prefix: &str) -> Self {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "tlcrs-ont-cli-{prefix}-{}-{id}",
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
fn ontology_binary_clean_refinement_emits_oxrdf_turtle_and_lean4() {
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

    let out = Command::new(bin())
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
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(0),
        "stdout={stdout}\nstderr={stderr}"
    );
    assert!(stdout.contains("ONTOLOGY_OK"), "{stdout}");
    assert!(stdout.contains("proof=no"), "{stdout}");

    let ttl = fs::read_to_string(&ttl_path).unwrap();
    assert!(ttl.contains("hasInvariant"), "{ttl}");
    assert!(ttl.contains("refines"), "{ttl}");
    assert!(ttl.contains("Abstract"), "{ttl}");

    let lean = fs::read_to_string(&lean_path).unwrap();
    assert!(lean.contains("theorem safety_TypeOK"), "{lean}");
    assert!(!lean.contains("sorry"), "{lean}");

    if let Some(lean_bin) = find_lean() {
        let lean_out = Command::new(lean_bin).arg(&lean_path).output().unwrap();
        let lean_err = String::from_utf8_lossy(&lean_out.stderr);
        assert!(lean_out.status.success(), "lean stderr={lean_err}\n{lean}");
        assert!(lean_err.is_empty(), "lean warnings={lean_err}");
    }
}

#[test]
fn ontology_binary_reports_gaps_in_llm_and_trace_json_modes() {
    let dir = TempDir::new("gaps");
    let spec_path = dir.write(
        "Standalone.tla",
        "---- MODULE Standalone ----\nEXTENDS Integers\nVARIABLES x, orphan\nInit == x = 0 /\\ orphan = 0\nNext == x' = 1 - x /\\ orphan' = orphan\nTypeOK == x \\in {0, 1}\n====\n",
    );
    let cfg_path = dir.write("Standalone.cfg", "INIT Init\nNEXT Next\n");

    let llm = Command::new(bin())
        .args([
            "--tlcrs-ontology",
            "--tlcrs-llm=stdout",
            "-config",
            cfg_path.to_str().unwrap(),
            spec_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let llm_out = String::from_utf8_lossy(&llm.stdout);
    assert_eq!(llm.status.code(), Some(6), "{llm_out}");
    assert!(llm_out.contains("ONTOLOGY_GAPS"), "{llm_out}");
    assert!(llm_out.contains("MISSING_REFINEMENT_EDGE"), "{llm_out}");
    assert!(llm_out.contains("DISCONNECTED_VARIABLE"), "{llm_out}");

    let json = Command::new(bin())
        .args([
            "--tlcrs-ontology",
            "--tlcrs-trace-json=stdout",
            "-config",
            cfg_path.to_str().unwrap(),
            spec_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let json_out = String::from_utf8_lossy(&json.stdout);
    assert_eq!(json.status.code(), Some(6), "{json_out}");
    assert!(
        json_out.contains("\"schema\": \"tlcrs.trace.v1\"")
            || json_out.contains("\"schema\":\"tlcrs.trace.v1\""),
        "{json_out}"
    );
    assert!(json_out.contains("ONTOLOGY_GAPS"), "{json_out}");
}

#[test]
fn ontology_binary_refuses_audit_combination() {
    let dir = TempDir::new("refuse");
    let spec_path = dir.write(
        "M.tla",
        "---- MODULE M ----\nVARIABLE x\nInit == x = 0\nNext == x' = x\n====\n",
    );
    let out = Command::new(bin())
        .args([
            "--tlcrs-audit",
            "--tlcrs-ontology",
            spec_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
}
