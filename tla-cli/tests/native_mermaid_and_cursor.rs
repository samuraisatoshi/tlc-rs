use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_tlc-rs"))
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn temp_dir(label: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "tlcrs-mermaid-test-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

#[test]
fn native_rust_mermaid_renders_safety_liveness_valid_and_sanitizes_injections() {
    let root = repo_root();
    let dir = temp_dir("cli-mermaid");

    let sap_out = dir.join("sap.mmd");
    let sap = Command::new(bin())
        .current_dir(root.join("examples/07-sap-pricing-br-2027"))
        .arg(format!("--tlcrs-mermaid={}", sap_out.display()))
        .args(["-config", "SapPricingBr2027_Buggy.cfg", "SapPricingBr2027"])
        .output()
        .expect("sap mermaid");
    assert_eq!(sap.status.code(), Some(12));
    let sap_mmd = fs::read_to_string(&sap_out).expect("read sap.mmd");
    assert!(sap_mmd.starts_with("stateDiagram-v2\n"), "{sap_mmd}");
    assert!(sap_mmd.contains("RunSapPricingProcedure"), "{sap_mmd}");
    assert!(
        sap_mmd.contains("Violated LegacyTaxesAndStExcludedFromVbc (INVARIANT_VIOLATED)"),
        "{sap_mmd}"
    );

    let live = Command::new(bin())
        .current_dir(root.join("examples/05-temporal-liveness-lasso"))
        .args(["-deadlock", "--tlcrs-mermaid", "UnfairChannel"])
        .output()
        .expect("lasso mermaid");
    assert_eq!(live.status.code(), Some(13));
    let live_mmd = String::from_utf8_lossy(&live.stdout);
    assert!(live_mmd.starts_with("stateDiagram-v2\n"), "{live_mmd}");
    assert!(live_mmd.contains("Back to step "), "{live_mmd}");

    let inj_tla = dir.join("InjectMmd.tla");
    let inj_cfg = dir.join("InjectMmd.cfg");
    fs::write(
        &inj_tla,
        "---- MODULE InjectMmd ----\nVARIABLE msg\nInit == msg = \"safe\"\nNext == msg' = \"pwn\\\";}]%%&#60-->S99\"\nInv == msg = \"safe\"\n====\n",
    )
    .expect("write inj tla");
    fs::write(&inj_cfg, "INIT Init\nNEXT Next\nINVARIANT Inv\n").expect("write inj cfg");
    let inj = Command::new(bin())
        .current_dir(&dir)
        .args(["--tlcrs-mermaid", "InjectMmd"])
        .output()
        .expect("inject mermaid");
    assert_eq!(inj.status.code(), Some(12));
    let inj_mmd = String::from_utf8_lossy(&inj.stdout);
    assert!(!inj_mmd.contains("%%"), "{inj_mmd}");
    assert!(!inj_mmd.contains("&#60"), "{inj_mmd}");
    assert!(!inj_mmd.contains("-->S99"), "{inj_mmd}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn mcp_check_run_includes_mermaid_in_readonly_and_cursor_plugin_manages_global_files() {
    let root = repo_root();
    let dir = temp_dir("mcp-and-cursor");
    let jail = dir.join("jail");
    fs::create_dir_all(&jail).expect("mkdir jail");
    let jail_canon = fs::canonicalize(&jail).expect("canon jail");
    let spec = jail_canon.join("Bug.tla");
    let cfg = jail_canon.join("Bug.cfg");
    fs::write(
        &spec,
        "---- MODULE Bug ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = x + 1\nInv == x < 1\n====\n",
    )
    .expect("spec");
    fs::write(&cfg, "INIT Init\nNEXT Next\nINVARIANT Inv\n").expect("cfg");

    let mut child = Command::new(bin())
        .arg("--tlcrs-mcp")
        .arg("--tlcrs-mcp-root")
        .arg(&jail_canon)
        .args(["--tlcrs-mcp-mode", "readonly"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn mcp");
    let mut stdin = child.stdin.take().expect("stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("stdout"));
    writeln!(
        stdin,
        "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{{\"protocolVersion\":\"2024-11-05\"}}}}"
    )
    .expect("init");
    let mut line = String::new();
    stdout.read_line(&mut line).expect("read init");
    line.clear();
    let spec_s = spec.display().to_string().replace('\\', "\\\\");
    writeln!(
        stdin,
        "{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_check_run\",\"arguments\":{{\"spec\":\"{spec_s}\"}}}}}}"
    )
    .expect("call");
    stdout.read_line(&mut line).expect("read call");
    assert!(line.contains("stateDiagram-v2"), "{line}");
    assert!(line.contains("Violated Inv"), "{line}");
    assert!(!jail_canon.join(".tlcrs").exists());
    drop(stdin);
    let _ = child.wait();

    let fake_home = dir.join("home");
    fs::create_dir_all(fake_home.join(".cursor")).expect("mkdir cursor");
    let cursor_mcp = fake_home.join(".cursor/mcp.json");
    fs::write(
        &cursor_mcp,
        "{\"mcpServers\":{\"Snyk\":{\"command\":\"snyk\",\"args\":[\"mcp\"]}}}\n",
    )
    .expect("seed cursor mcp");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(&cursor_mcp, fs::Permissions::from_mode(0o600)).expect("chmod 600");
    }

    let inst = Command::new("python3")
        .arg(root.join("addons/tlc-rs-plugin"))
        .args(["install", "cursor"])
        .env("HOME", &fake_home)
        .env("TLCRS_BIN", "/opt/homebrew/bin/tlc-rs")
        .output()
        .expect("install cursor");
    assert_eq!(inst.status.code(), Some(0));
    assert!(fake_home.join(".cursor/skills/tlc-rs/SKILL.md").is_file());
    let mcp_after = fs::read_to_string(&cursor_mcp).expect("read mcp");
    assert!(mcp_after.contains("\"Snyk\""), "{mcp_after}");
    assert!(mcp_after.contains("\"tlc-rs\""), "{mcp_after}");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = fs::metadata(&cursor_mcp)
            .expect("meta")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }

    let uninst = Command::new("python3")
        .arg(root.join("addons/tlc-rs-plugin"))
        .args(["uninstall", "cursor"])
        .env("HOME", &fake_home)
        .output()
        .expect("uninstall cursor");
    assert_eq!(uninst.status.code(), Some(0));
    assert!(!fake_home.join(".cursor/skills/tlc-rs").exists());
    let mcp_clean = fs::read_to_string(fake_home.join(".cursor/mcp.json")).expect("read mcp clean");
    assert!(mcp_clean.contains("\"Snyk\""), "{mcp_clean}");
    assert!(!mcp_clean.contains("\"tlc-rs\""), "{mcp_clean}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn dump_mermaid_exports_full_state_graph_caps_max_nodes_and_sanitizes_labels() {
    let root = repo_root();
    let dir = temp_dir("dump-mermaid");

    let full_file = dir.join("tpc_full.mmd");
    let full = Command::new(bin())
        .current_dir(root.join("examples/01-valid-exhaustive"))
        .arg("--tlcrs-llm")
        .arg(format!("--tlcrs-dump-mermaid={}", full_file.display()))
        .arg("TwoPhaseCommit")
        .output()
        .expect("full dump mermaid");
    assert_eq!(full.status.code(), Some(0));
    let full_tsv = String::from_utf8_lossy(&full.stdout);
    assert!(
        full_tsv.contains("WHAT\tVALID_EXHAUSTIVE\texit=0\tproof=yes"),
        "{full_tsv}"
    );
    let full_mmd = fs::read_to_string(&full_file).expect("read tpc_full.mmd");
    assert!(full_mmd.starts_with("stateDiagram-v2\n"), "{full_mmd}");
    assert!(full_mmd.contains("    [*] --> S1\n"), "{full_mmd}");
    assert!(full_mmd.contains(" as S29\n"), "{full_mmd}");
    assert!(!full_mmd.contains(" as S30\n"), "{full_mmd}");
    assert!(full_mmd.contains(" : RMPrepare\n"), "{full_mmd}");
    assert!(!full_mmd.contains("Truncated at "), "{full_mmd}");

    let capped = Command::new(bin())
        .current_dir(root.join("examples/01-valid-exhaustive"))
        .env("TLCRS_DUMP_MERMAID", "stdout")
        .env("TLCRS_DUMP_MERMAID_MAX", "6")
        .arg("TwoPhaseCommit")
        .output()
        .expect("capped dump mermaid");
    assert_eq!(capped.status.code(), Some(0));
    let capped_mmd = String::from_utf8_lossy(&capped.stdout);
    assert!(capped_mmd.starts_with("stateDiagram-v2\n"), "{capped_mmd}");
    assert!(capped_mmd.contains(" as S6\n"), "{capped_mmd}");
    assert!(!capped_mmd.contains(" as S7\n"), "{capped_mmd}");
    assert!(
        capped_mmd.contains("note right of S6 : Truncated at 6 of 29 states - 23 states and "),
        "{capped_mmd}"
    );

    let bad_max = Command::new(bin())
        .current_dir(root.join("examples/01-valid-exhaustive"))
        .args([
            "--tlcrs-dump-mermaid",
            "--tlcrs-dump-mermaid-max=0",
            "TwoPhaseCommit",
        ])
        .output()
        .expect("bad max");
    assert_eq!(bad_max.status.code(), Some(1));

    let refused_sim = Command::new(bin())
        .current_dir(root.join("examples/01-valid-exhaustive"))
        .args([
            "-simulate",
            "num=2",
            "--tlcrs-dump-mermaid",
            "TwoPhaseCommit",
        ])
        .output()
        .expect("refused simulate dump mermaid");
    assert_eq!(refused_sim.status.code(), Some(2));
    assert!(refused_sim.stdout.is_empty());

    let inj_tla = dir.join("GraphInj.tla");
    let inj_cfg = dir.join("GraphInj.cfg");
    fs::write(
        &inj_tla,
        "---- MODULE GraphInj ----\nVARIABLE msg\nInit == msg = \"init\"\nStep == msg = \"init\" /\\ msg' = \"evil\\\";}]%%&#60-->S99\"\nDone == msg /= \"init\" /\\ UNCHANGED msg\nNext == Step \\/ Done\n====\n",
    )
    .expect("write graph inj tla");
    fs::write(&inj_cfg, "INIT Init\nNEXT Next\n").expect("write graph inj cfg");
    let inj = Command::new(bin())
        .current_dir(&dir)
        .args(["--tlcrs-dump-mermaid", "GraphInj"])
        .output()
        .expect("run graph inj");
    assert_eq!(inj.status.code(), Some(0));
    let inj_out = String::from_utf8_lossy(&inj.stdout);
    assert!(inj_out.contains("S1 --> S2 : Step"), "{inj_out}");
    assert!(!inj_out.contains("%%"), "{inj_out}");
    assert!(!inj_out.contains("&#60"), "{inj_out}");
    assert!(!inj_out.contains("-->S99"), "{inj_out}");

    let _ = fs::remove_dir_all(&dir);
}
