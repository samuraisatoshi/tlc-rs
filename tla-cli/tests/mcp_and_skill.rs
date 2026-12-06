use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

static SEQ: AtomicU64 = AtomicU64::new(0);

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_tlc-rs"))
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn temp_dir(label: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("tlcrs-mcp-test-{label}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

#[test]
fn sterile_mcp_server_works_with_zero_external_tools_or_java() {
    let dir = temp_dir("sterile-mcp");
    let home = dir.join("tlc-home");
    fs::create_dir_all(&home).expect("mkdir home");
    let tla = dir.join("McpPcal.tla");
    let cfg = dir.join("McpPcal.cfg");
    fs::write(
        &tla,
        "\
---- MODULE McpPcal ----
EXTENDS Naturals
(* --algorithm McpPcal {
  variables n = 0;
  {
    Tick:
      while (n < 2) {
        n := n + 1;
      }
  }
} *)
Safe == n <= 2
====
",
    )
    .expect("write tla");
    fs::write(
        &cfg,
        "SPECIFICATION Spec\nINVARIANT Safe\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write cfg");

    let mut child = Command::new(bin())
        .arg("--tlcrs-mcp")
        .env_clear()
        .env("TLCRS_HOME", &home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn sterile mcp");

    let mut stdin = child.stdin.take().expect("stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("stdout"));

    let mut call = |req: &str| -> String {
        writeln!(stdin, "{req}").expect("write rpc");
        stdin.flush().expect("flush");
        if req.contains("\"notifications/") {
            return String::new();
        }
        let mut line = String::new();
        stdout.read_line(&mut line).expect("read rpc");
        line
    };

    let init = call("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2024-11-05\"}}");
    assert!(
        init.contains("\"protocolVersion\":\"2024-11-05\""),
        "{init}"
    );
    assert!(init.contains("\"name\":\"tlc-rs\""), "{init}");

    let _ = call("{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}");

    let list = call("{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\"}");
    assert!(list.contains("tlcrs_sany_check"), "{list}");
    assert!(list.contains("tlcrs_pcal_translate"), "{list}");
    assert!(list.contains("tlcrs_check_run"), "{list}");
    assert!(list.contains("tlcrs_runs_query"), "{list}");
    assert!(list.contains("tlcrs_runs_control"), "{list}");

    let tla_str = tla.display().to_string().replace('\\', "\\\\");
    let pcal_res = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_pcal_translate\",\"arguments\":{{\"spec\":\"{tla_str}\"}}}}}}"
    ));
    assert!(pcal_res.contains("\"isError\":false"), "{pcal_res}");
    assert!(pcal_res.contains("PCAL_TRANSLATED"), "{pcal_res}");

    let sany_res = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_sany_check\",\"arguments\":{{\"spec\":\"{tla_str}\"}}}}}}"
    ));
    assert!(sany_res.contains("\"isError\":false"), "{sany_res}");
    assert!(sany_res.contains("SANY_VALID"), "{sany_res}");

    let check_res = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":5,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_check_run\",\"arguments\":{{\"spec\":\"{tla_str}\"}}}}}}"
    ));
    assert!(check_res.contains("\"isError\":false"), "{check_res}");
    assert!(check_res.contains("VALID_EXHAUSTIVE"), "{check_res}");
    assert!(check_res.contains("tlcrs.trace.v1"), "{check_res}");

    let inf_tla = dir.join("InfMcp.tla");
    let inf_cfg = dir.join("InfMcp.cfg");
    fs::write(
        &inf_tla,
        "---- MODULE InfMcp ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = x + 1\nInv == x >= 0\n====\n",
    )
    .expect("inf tla");
    fs::write(
        &inf_cfg,
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("inf cfg");
    let inf_str = inf_tla.display().to_string().replace('\\', "\\\\");
    let home_str = home.display().to_string().replace('\\', "\\\\");

    let async_res = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":6,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_check_run\",\"arguments\":{{\"spec\":\"{inf_str}\",\"async_run\":true,\"max_time\":\"20s\",\"home\":\"{home_str}\"}}}}}}"
    ));
    assert!(
        async_res.contains("\\\"status\\\":\\\"running\\\""),
        "{async_res}"
    );

    thread::sleep(Duration::from_millis(350));
    let query_res = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_runs_query\",\"arguments\":{{\"home\":\"{home_str}\"}}}}}}"
    ));
    assert!(query_res.contains("DECISION="), "{query_res}");

    let pause_res = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":8,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_runs_control\",\"arguments\":{{\"action\":\"pause\",\"home\":\"{home_str}\"}}}}}}"
    ));
    assert!(pause_res.contains("\"isError\":false"), "{pause_res}");

    drop(stdin);
    let status = child.wait().expect("wait mcp");
    assert!(status.success());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn mcp_config_prints_claude_opencode_and_antigravity_snippets() {
    for (host, marker) in [
        ("claude", "claude mcp add tlc-rs"),
        ("opencode", "https://opencode.ai/config.json"),
        ("antigravity", "\"mcpServers\""),
        ("all", "opencode.json"),
    ] {
        let out = Command::new(bin())
            .args(["--tlcrs-mcp-config", host])
            .output()
            .expect("mcp-config");
        assert_eq!(out.status.code(), Some(0));
        let txt = String::from_utf8_lossy(&out.stdout);
        assert!(txt.contains(marker), "{host}: {txt}");
    }
}

#[test]
fn skill_tree_enforces_lazy_reader_budget_asd_ste100_and_host_independence() {
    let skill_dir = repo_root().join(".agents/skills/tlc-rs");
    let skill_md = skill_dir.join("SKILL.md");
    let root_text = fs::read_to_string(&skill_md).expect("read SKILL.md");
    let root_lines = root_text.lines().count();
    assert!(
        root_lines <= 45,
        "SKILL.md must stay <= 45 lines for context budget, got {root_lines}"
    );
    assert!(
        !root_text.to_ascii_lowercase().contains("agent-c"),
        "SKILL.md must have zero coupling to agent-c"
    );

    let mut link_count = 0usize;
    for line in root_text.lines() {
        if let Some((_, after)) = line.split_once("](./") {
            if let Some((rel, _)) = after.split_once(')') {
                let target = skill_dir.join(rel);
                assert!(
                    target.is_file(),
                    "broken lazy-reader link: {}",
                    target.display()
                );
                link_count += 1;
            }
        }
    }
    assert!(
        link_count >= 7,
        "expected >= 7 thematic lazy-reader links, got {link_count}"
    );

    let mut all_md = vec![skill_md];
    collect_md(&skill_dir.join("references"), &mut all_md);
    assert!(all_md.len() >= 8);

    for path in all_md {
        let content = fs::read_to_string(&path).expect("read md");
        let lines = content.lines().count();
        assert!(
            lines <= 75,
            "{} exceeds 75-line lazy-reader cap ({lines})",
            path.display()
        );
        assert!(
            !content.to_ascii_lowercase().contains("agent-c"),
            "{} must have zero coupling to agent-c",
            path.display()
        );
        for line in content.lines() {
            let trimmed = line.trim();
            if let Some(dot) = trimmed.find(". ") {
                if trimmed[..dot].chars().all(|c| c.is_ascii_digit()) {
                    let rule = trimmed[dot + 2..].trim();
                    let words = rule.split_whitespace().count();
                    assert!(
                        words <= 20,
                        "ASD-STE100 violation (>20 words = {words}) in {}: {rule}",
                        path.display()
                    );
                    let first_ch = rule.chars().next().unwrap_or(' ');
                    assert!(
                        first_ch.is_ascii_uppercase(),
                        "ASD-STE100 rule must start with imperative verb in {}: {rule}",
                        path.display()
                    );
                }
            }
        }
    }
}

fn collect_md(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("read_dir") {
        let p = entry.expect("entry").path();
        if p.is_dir() {
            collect_md(&p, out);
        } else if p.extension().and_then(|s| s.to_str()) == Some("md") {
            out.push(p);
        }
    }
}
