use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct LibWorkspace {
    root: PathBuf,
    spec_dir: PathBuf,
    lib_a: PathBuf,
    lib_b: PathBuf,
}

impl LibWorkspace {
    fn new(label: &str) -> LibWorkspace {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("v091-pr4-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let spec_dir = root.join("spec");
        let lib_a = root.join("lib_a");
        let lib_b = root.join("lib_b");
        fs::create_dir_all(&spec_dir).expect("spec_dir");
        fs::create_dir_all(&lib_a).expect("lib_a");
        fs::create_dir_all(&lib_b).expect("lib_b");
        LibWorkspace {
            root,
            spec_dir,
            lib_a,
            lib_b,
        }
    }

    fn write(&self, dir: &Path, name: &str, content: &str) {
        fs::write(dir.join(name), content).expect("write file");
    }

    fn run(&self, args: &[&str], tla_library: Option<&str>) -> (Option<i32>, String, String) {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_tlc-rs"));
        cmd.current_dir(&self.spec_dir).args(args);
        for (name, _) in std::env::vars() {
            if name.starts_with("TLCRS_") || name == "TLA_LIBRARY" {
                cmd.env_remove(name);
            }
        }
        if let Some(val) = tla_library {
            cmd.env("TLA_LIBRARY", val);
        }
        let out = cmd.output().expect("run tlc-rs");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }
}

impl Drop for LibWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn library_paths_resolve_transitive_modules_via_cli_and_env() {
    let ws = LibWorkspace::new("transitive");
    ws.write(
        &ws.lib_b,
        "LibBase.tla",
        "---- MODULE LibBase ----\nEXTENDS Naturals\nBaseInc(n) == n + 1\n====\n",
    );
    ws.write(
        &ws.lib_a,
        "LibWrap.tla",
        "---- MODULE LibWrap ----\nEXTENDS LibBase\nWrapInc(n) == BaseInc(n)\n====\n",
    );
    ws.write(
        &ws.spec_dir,
        "Main.tla",
        "\
---- MODULE Main ----
EXTENDS Naturals, LibWrap
VARIABLE x
Init == x = 0
Next == (x < 2 /\\ x' = WrapInc(x)) \\/ (x = 2 /\\ x' = 2)
Inv == x \\in 0..2
====
",
    );
    ws.write(
        &ws.spec_dir,
        "Main.cfg",
        "INIT Init\nNEXT Next\nINVARIANT Inv\n",
    );

    let (missing_rc, _, _) = ws.run(&["-workers", "1", "Main.tla"], None);
    assert_eq!(missing_rc, Some(150));

    let a_str = ws.lib_a.display().to_string();
    let b_str = ws.lib_b.display().to_string();
    let joined = std::env::join_paths([&ws.lib_a, &ws.lib_b])
        .expect("join_paths")
        .to_string_lossy()
        .into_owned();

    let (rc_i, out_i, err_i) = ws.run(
        &["-workers", "1", "-I", &a_str, "-I", &b_str, "Main.tla"],
        None,
    );
    assert_eq!(rc_i, Some(0), "stdout:\n{out_i}\nstderr:\n{err_i}");

    let (rc_lib, out_lib, err_lib) = ws.run(&["-workers", "1", "--lib", &joined, "Main.tla"], None);
    assert_eq!(rc_lib, Some(0), "stdout:\n{out_lib}\nstderr:\n{err_lib}");

    let dtla = format!("-DTLA-Library={joined}");
    let (rc_d, out_d, err_d) = ws.run(&["-workers", "1", &dtla, "Main.tla"], None);
    assert_eq!(rc_d, Some(0), "stdout:\n{out_d}\nstderr:\n{err_d}");

    let (rc_env, out_env, err_env) = ws.run(&["-workers", "1", "Main.tla"], Some(&joined));
    assert_eq!(rc_env, Some(0), "stdout:\n{out_env}\nstderr:\n{err_env}");

    let (rc_sany, out_sany, err_sany) = ws.run(&["--tlcrs-sany", "-I", &joined, "Main.tla"], None);
    assert_eq!(rc_sany, Some(0), "stdout:\n{out_sany}\nstderr:\n{err_sany}");

    let (rc_audit, out_audit, err_audit) =
        ws.run(&["--tlcrs-audit", "--lib", &joined, "Main.tla"], None);
    assert_eq!(
        rc_audit,
        Some(0),
        "stdout:\n{out_audit}\nstderr:\n{err_audit}"
    );
}

#[test]
fn library_precedence_prefers_spec_dir_then_cli_then_env() {
    let ws = LibWorkspace::new("precedence");
    ws.write(
        &ws.lib_a,
        "Shared.tla",
        "---- MODULE Shared ----\nVal == 1\n====\n",
    );
    ws.write(
        &ws.lib_b,
        "Shared.tla",
        "---- MODULE Shared ----\nVal == 2\n====\n",
    );
    ws.write(
        &ws.spec_dir,
        "Check.tla",
        "\
---- MODULE Check ----
EXTENDS Naturals, Shared
VARIABLE x
Init == x = Val
Next == x' = x
Inv1 == x = 1
Inv3 == x = 3
====
",
    );
    ws.write(
        &ws.spec_dir,
        "C1.cfg",
        "INIT Init\nNEXT Next\nINVARIANT Inv1\n",
    );
    ws.write(
        &ws.spec_dir,
        "C3.cfg",
        "INIT Init\nNEXT Next\nINVARIANT Inv3\n",
    );

    let a_str = ws.lib_a.display().to_string();
    let b_str = ws.lib_b.display().to_string();
    let (rc_cli_wins, out, err) = ws.run(
        &[
            "-workers",
            "1",
            "-I",
            &a_str,
            "-config",
            "C1.cfg",
            "Check.tla",
        ],
        Some(&b_str),
    );
    assert_eq!(rc_cli_wins, Some(0), "stdout:\n{out}\nstderr:\n{err}");

    ws.write(
        &ws.spec_dir,
        "Shared.tla",
        "---- MODULE Shared ----\nVal == 3\n====\n",
    );
    let (rc_spec_wins, out2, err2) = ws.run(
        &[
            "-workers",
            "1",
            "-I",
            &a_str,
            "-config",
            "C3.cfg",
            "Check.tla",
        ],
        Some(&b_str),
    );
    assert_eq!(rc_spec_wins, Some(0), "stdout:\n{out2}\nstderr:\n{err2}");
}

#[test]
fn tool_and_nowarning_suppress_stderr_noise_while_llm_keeps_engine_facts() {
    let ws = LibWorkspace::new("stderr-ux");
    ws.write(
        &ws.spec_dir,
        "Clean.tla",
        "\
---- MODULE Clean ----
EXTENDS Naturals
VARIABLES x, unusedVar
Init == x = 0 /\\ unusedVar = 0
Next == (x < 2 /\\ x' = x + 1 /\\ unusedVar' = unusedVar) \\/ (x = 2 /\\ UNCHANGED <<x, unusedVar>>)
Inv == x \\in 0..2
====
",
    );
    ws.write(
        &ws.spec_dir,
        "Clean.cfg",
        "INIT Init\nNEXT Next\nINVARIANT Inv\n",
    );

    let (rc_tool, out_tool, err_tool) = ws.run(&["-workers", "1", "-tool", "Clean.tla"], None);
    assert_eq!(rc_tool, Some(0), "stdout:\n{out_tool}\nstderr:\n{err_tool}");
    assert!(
        err_tool.trim().is_empty(),
        "expected empty stderr under -tool, got:\n{err_tool}"
    );

    let (rc_nw, out_nw, err_nw) = ws.run(&["-workers", "1", "-nowarning", "Clean.tla"], None);
    assert_eq!(rc_nw, Some(0), "stdout:\n{out_nw}\nstderr:\n{err_nw}");
    assert!(
        err_nw.trim().is_empty(),
        "expected empty stderr under -nowarning, got:\n{err_nw}"
    );

    let (rc_llm, out_llm, err_llm) = ws.run(
        &[
            "-workers",
            "1",
            "-nowarning",
            "--tlcrs-llm=stdout",
            "Clean.tla",
        ],
        None,
    );
    assert_eq!(rc_llm, Some(0), "stdout:\n{out_llm}\nstderr:\n{err_llm}");
    assert!(
        out_llm.contains("engine=flat-jit"),
        "expected engine metadata in --tlcrs-llm output:\n{out_llm}"
    );
}

#[test]
fn mcp_scrubs_tla_library_outside_root() {
    use std::io::Write;
    use std::process::Stdio;
    let ws = LibWorkspace::new("mcp-scrub");
    ws.write(
        &ws.lib_a,
        "SecretLib.tla",
        "---- MODULE SecretLib ----\nVal == 1\n====\n",
    );
    ws.write(
        &ws.spec_dir,
        "UseSecret.tla",
        "\
---- MODULE UseSecret ----
EXTENDS Naturals, SecretLib
VARIABLE x
Init == x = Val
Next == x' = x
====
",
    );
    use std::io::{BufRead, BufReader};
    let req = format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_sany_check\",\"arguments\":{{\"spec\":\"{}\"}}}}}}",
        ws.spec_dir.join("UseSecret.tla").display().to_string().replace('\\', "\\\\")
    );
    let mut child = Command::new(env!("CARGO_BIN_EXE_tlc-rs"))
        .args(["--tlcrs-mcp", "--tlcrs-mcp-root"])
        .arg(&ws.spec_dir)
        .env("TLA_LIBRARY", &ws.lib_a)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn mcp");
    let mut stdin = child.stdin.take().expect("stdin");
    let mut reader = BufReader::new(child.stdout.take().expect("stdout"));
    writeln!(stdin, "{req}").expect("write req");
    stdin.flush().expect("flush");
    let mut line = String::new();
    reader.read_line(&mut line).expect("read resp");
    drop(stdin);
    let _ = child.wait();
    assert!(
        line.contains("\\\"exit\\\":150"),
        "expected MCP to scrub TLA_LIBRARY and fail with exit 150, got:\n{line}"
    );
}
