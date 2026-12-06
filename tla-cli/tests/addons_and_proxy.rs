use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static ADDON_SEQ: AtomicU64 = AtomicU64::new(0);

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
    let n = ADDON_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "tlcrs-addon-test-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

#[test]
fn classic_cli_sovereignty_rejects_orphan_mcp_flags_and_runs_unimpaired() {
    let dir = temp_dir("classic-cli");
    let tla = dir.join("PureCli.tla");
    let cfg = dir.join("PureCli.cfg");
    fs::write(
        &tla,
        "---- MODULE PureCli ----\nVARIABLE x\nInit == x = 0\nNext == x' = x\nInv == x = 0\n====\n",
    )
    .expect("tla");
    fs::write(
        &cfg,
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("cfg");

    for orphan in [
        vec!["--tlcrs-mcp-mode", "readonly", "PureCli"],
        vec!["--tlcrs-mcp-root", "/tmp", "PureCli"],
    ] {
        let out = Command::new(bin())
            .current_dir(&dir)
            .args(&orphan)
            .output()
            .expect("orphan run");
        assert_eq!(out.status.code(), Some(1));
        let combined = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            combined.contains("Error: unrecognized option:"),
            "{combined}"
        );
    }

    let ok_out = Command::new(bin())
        .current_dir(&dir)
        .args(["-config", "PureCli.cfg", "PureCli"])
        .output()
        .expect("classic run");
    assert_eq!(ok_out.status.code(), Some(0));
    let txt = String::from_utf8_lossy(&ok_out.stdout);
    assert!(txt.contains("Model checking completed. No error has been found."));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn confined_readonly_mcp_enforces_root_jails_symlinks_and_blocks_mutations() {
    let base = temp_dir("confined-mcp");
    let work = base.join("work");
    let outside = base.join("outside");
    fs::create_dir_all(&work).expect("work");
    fs::create_dir_all(&outside).expect("outside");

    let clean_dir = work.join("clean");
    fs::create_dir_all(&clean_dir).expect("clean dir");
    let inside_tla = clean_dir.join("Inside.tla");
    let inside_cfg = clean_dir.join("Inside.cfg");
    fs::write(
        &inside_tla,
        "---- MODULE Inside ----\nVARIABLE x\nInit == x = 0\nNext == x' = x\nInv == x = 0\n====\n",
    )
    .expect("inside tla");
    fs::write(
        &inside_cfg,
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("inside cfg");

    let secret_tla = outside.join("Secret.tla");
    fs::write(
        &secret_tla,
        "---- MODULE Secret ----\nVARIABLE y\nInit == y = 1\nNext == y' = y\n====\n",
    )
    .expect("secret tla");

    #[cfg(unix)]
    let (link_file, link_parent) = {
        use std::os::unix::fs::symlink;
        let lf = work.join("LinkSecret.tla");
        let lp = work.join("escaped_sub");
        symlink(&secret_tla, &lf).expect("symlink file");
        symlink(&outside, &lp).expect("symlink dir");
        (Some(lf), Some(lp.join("Ghost.tla")))
    };
    #[cfg(not(unix))]
    let (link_file, link_parent): (Option<PathBuf>, Option<PathBuf>) = (None, None);

    let mut child = Command::new(bin())
        .arg("--tlcrs-mcp")
        .arg("--tlcrs-mcp-root")
        .arg(&work)
        .args(["--tlcrs-mcp-mode", "readonly"])
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn confined mcp");

    let mut stdin = child.stdin.take().expect("stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("stdout"));

    let mut send = |req: &str| -> String {
        writeln!(stdin, "{req}").expect("write");
        stdin.flush().expect("flush");
        let mut line = String::new();
        stdout.read_line(&mut line).expect("read");
        line
    };

    let inside_str = inside_tla.display().to_string().replace('\\', "\\\\");
    let ok_sany = send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_sany_check\",\"arguments\":{{\"spec\":\"{inside_str}\"}}}}}}"
    ));
    assert!(ok_sany.contains("SANY_VALID"), "{ok_sany}");

    let ok_check = send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_check_run\",\"arguments\":{{\"spec\":\"{inside_str}\"}}}}}}"
    ));
    assert!(ok_check.contains("\\\"proof\\\":true"), "{ok_check}");

    let secret_str = secret_tla.display().to_string().replace('\\', "\\\\");
    for (id, bad_call) in [
        (
            3,
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_sany_check\",\"arguments\":{{\"spec\":\"{secret_str}\"}}}}}}"
            ),
        ),
        (
            4,
            "{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"tools/call\",\"params\":{\"name\":\"tlcrs_sany_check\",\"arguments\":{\"spec\":\"../outside/Secret.tla\"}}}".to_string(),
        ),
        (
            5,
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":5,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_pcal_translate\",\"arguments\":{{\"spec\":\"{inside_str}\"}}}}}}"
            ),
        ),
        (
            6,
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":6,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_check_run\",\"arguments\":{{\"spec\":\"{inside_str}\",\"async_run\":true}}}}}}"
            ),
        ),
        (
            7,
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_check_run\",\"arguments\":{{\"spec\":\"{inside_str}\",\"translate_pcal\":true}}}}}}"
            ),
        ),
        (
            8,
            "{\"jsonrpc\":\"2.0\",\"id\":8,\"method\":\"tools/call\",\"params\":{\"name\":\"tlcrs_runs_query\",\"arguments\":{}}}".to_string(),
        ),
        (
            9,
            "{\"jsonrpc\":\"2.0\",\"id\":9,\"method\":\"tools/call\",\"params\":{\"name\":\"tlcrs_runs_control\",\"arguments\":{\"action\":\"list\"}}}".to_string(),
        ),
    ] {
        let resp = send(&bad_call);
        assert!(resp.contains("-32602"), "id {id} expected -32602, got {resp}");
    }

    if let Some(lf) = link_file {
        let lf_str = lf.display().to_string().replace('\\', "\\\\");
        let resp = send(&format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":10,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_sany_check\",\"arguments\":{{\"spec\":\"{lf_str}\"}}}}}}"
        ));
        assert!(resp.contains("-32602"), "{resp}");
    }
    if let Some(lp) = link_parent {
        let lp_str = lp.display().to_string().replace('\\', "\\\\");
        let resp = send(&format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":11,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_sany_check\",\"arguments\":{{\"spec\":\"{lp_str}\"}}}}}}"
        ));
        assert!(resp.contains("-32602"), "{resp}");
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let sub = work.join("transitive");
        fs::create_dir_all(&sub).expect("sub");
        let t_tla = sub.join("Trans.tla");
        fs::write(
            &t_tla,
            "---- MODULE Trans ----\nVARIABLE x\nInit == x = 0\nNext == x' = x\n====\n",
        )
        .expect("trans tla");
        let ext_cfg = outside.join("Ext.cfg");
        fs::write(&ext_cfg, "INIT Init\nNEXT Next\n").expect("ext cfg");
        symlink(&ext_cfg, sub.join("Trans.cfg")).expect("symlink cfg");
        let t_str = t_tla.display().to_string().replace('\\', "\\\\");
        let resp = send(&format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":12,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_sany_check\",\"arguments\":{{\"spec\":\"{t_str}\"}}}}}}"
        ));
        assert!(
            resp.contains("-32602"),
            "transitive cfg symlink must fail: {resp}"
        );
    }

    drop(stdin);
    let _ = child.wait();
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn mcp_config_pack_plugins_and_statechart_mermaid_work_end_to_end() {
    for (host, marker) in [
        ("codex", "[mcp_servers.tlc-rs]"),
        ("grok", "grok mcp add tlc-rs"),
        ("hermes", "trust: \"full\""),
        ("cursor", "\"mcpServers\""),
        ("all", "[mcp_servers.tlc-rs]"),
    ] {
        let out = Command::new(bin())
            .args(["--tlcrs-mcp-config", host])
            .output()
            .expect("mcp-config");
        assert_eq!(out.status.code(), Some(0));
        let txt = String::from_utf8_lossy(&out.stdout);
        assert!(txt.contains(marker), "{host}: {txt}");
    }

    let root = repo_root();
    let dist = temp_dir("packed-plugins");
    let pack = Command::new("bash")
        .arg(root.join("addons/pack-plugins.sh"))
        .arg(&dist)
        .env("TLCRS_BIN", bin())
        .output()
        .expect("pack-plugins.sh");
    assert_eq!(
        pack.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&pack.stderr)
    );

    for host in ["antigravity", "grok", "codex", "hermes", "cursor"] {
        let bundled_skill = dist.join(host).join("skills/tlc-rs/SKILL.md");
        let bundled_ref = dist
            .join(host)
            .join("skills/tlc-rs/references/05-statechart/statechart-mermaid.md");
        assert!(bundled_skill.is_file(), "missing skill for {host}");
        assert!(bundled_ref.is_file(), "missing statechart ref for {host}");
        assert!(
            !root
                .join("addons/plugins")
                .join(host)
                .join("skills/tlc-rs/SKILL.md")
                .exists(),
            "source tree must not duplicate SKILL.md for {host}"
        );
    }

    let mmd_inv = Command::new("python3")
        .arg(root.join("addons/statechart/trace-to-mermaid.py"))
        .arg(root.join("examples/03-invariant-violation/trace.json"))
        .output()
        .expect("mermaid inv");
    assert_eq!(mmd_inv.status.code(), Some(0));
    let inv_txt = String::from_utf8_lossy(&mmd_inv.stdout);
    assert!(inv_txt.starts_with("stateDiagram-v2"), "{inv_txt}");
    assert!(inv_txt.contains("Violated"), "{inv_txt}");

    let mmd_lasso = Command::new("python3")
        .arg(root.join("addons/statechart/trace-to-mermaid.py"))
        .arg(root.join("examples/05-temporal-liveness-lasso/trace.json"))
        .output()
        .expect("mermaid lasso");
    assert_eq!(mmd_lasso.status.code(), Some(0));
    let lasso_txt = String::from_utf8_lossy(&mmd_lasso.stdout);
    assert!(lasso_txt.contains("Back-edge (LASSO)"), "{lasso_txt}");

    let dot_file = dist.join("graph.dot");
    fs::write(
        &dot_file,
        "digraph G {\n  1 -> 2;\n  1 [label=\"x = 0\"];\n  2 [label=\"x = 1\"];\n}\n",
    )
    .expect("write dot");
    let mmd_dot = Command::new("python3")
        .arg(root.join("addons/statechart/trace-to-mermaid.py"))
        .arg(&dot_file)
        .output()
        .expect("mermaid dot");
    assert_eq!(mmd_dot.status.code(), Some(0));
    let dot_txt = String::from_utf8_lossy(&mmd_dot.stdout);
    assert!(dot_txt.contains("N_1 --> N_2"), "{dot_txt}");

    let evil_json = dist.join("evil.json");
    fs::write(
        &evil_json,
        "{\"verdict\":null,\"violated_property\":\"<b>Inv</b>\",\"lasso_start_step\":true,\"steps\":[{\"step\":\"1\\n%%{init:{}}%%\",\"action\":null,\"changes\":{\"k\":\"v-->x```\"}}]}",
    )
    .expect("write evil json");
    let mmd_evil = Command::new("python3")
        .arg(root.join("addons/statechart/trace-to-mermaid.py"))
        .arg(&evil_json)
        .output()
        .expect("mermaid evil");
    assert_eq!(mmd_evil.status.code(), Some(0));
    let evil_txt = String::from_utf8_lossy(&mmd_evil.stdout);
    assert!(!evil_txt.contains("%%"), "{evil_txt}");
    assert!(!evil_txt.contains("<b>"), "{evil_txt}");
    assert!(!evil_txt.contains("```"), "{evil_txt}");
    assert!(!evil_txt.contains("STrue"), "{evil_txt}");

    let bad_pack = Command::new("bash")
        .arg(root.join("addons/pack-plugins.sh"))
        .arg(&root)
        .output()
        .expect("bad pack");
    assert_ne!(bad_pack.status.code(), Some(0));

    let hermes_yml = fs::read_to_string(dist.join("hermes/plugin.yaml")).expect("hermes yaml");
    assert!(
        hermes_yml.contains(&bin().display().to_string()),
        "{hermes_yml}"
    );

    for doc in [
        root.join("AGENTS.md"),
        root.join("addons/README.md"),
        root.join("addons/homebrew/README.md"),
        root.join("addons/mcp-proxy/README.md"),
        root.join("addons/plugins/antigravity/rules/AGENTS.md"),
    ] {
        let txt = fs::read_to_string(&doc).expect("read doc");
        for line in txt.lines() {
            let t = line.trim();
            if let Some(dot) = t.find(". ") {
                if t[..dot].chars().all(|c| c.is_ascii_digit()) {
                    let rule = t[dot + 2..].trim();
                    let words = rule.split_whitespace().count();
                    assert!(
                        words <= 20,
                        "ASD-STE100 >20 words ({words}) in {}: {rule}",
                        doc.display()
                    );
                }
            }
        }
    }

    let _ = fs::remove_dir_all(&dist);
}

#[test]
fn remote_installer_tlc_rs_plugin_and_homebrew_formulas_verify_end_to_end() {
    let root = repo_root();
    let dir = temp_dir("brew-and-installer");
    let rel_dir = dir.join("release");
    let fake_home = dir.join("home");
    let prefix_only = dir.join("prefix-only");
    let prefix_full = dir.join("prefix-full");
    fs::create_dir_all(&rel_dir).expect("rel");
    fs::create_dir_all(&fake_home).expect("home");

    let build_addons = Command::new("bash")
        .arg(root.join("addons/build-release-addons.sh"))
        .arg("v0.5.0")
        .arg(&rel_dir)
        .output()
        .expect("build-release-addons");
    assert_eq!(
        build_addons.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&build_addons.stderr)
    );

    let mock_prep = Command::new("python3")
        .args([
            "-c",
            "\
import hashlib, pathlib, shutil, sys, tarfile
rel, bin_src = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
targets = [
    'aarch64-apple-darwin',
    'x86_64-apple-darwin',
    'aarch64-unknown-linux-gnu',
    'x86_64-unknown-linux-gnu',
]
for t in targets:
    pkg = f'tlc-rs-v0.5.0-{t}'
    st = rel / pkg
    st.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(bin_src, st / 'tlc-rs')
    (st / 'LICENSE').write_text('MIT\\n', encoding='utf-8')
    (st / 'NOTICE').write_text('NOTICE\\n', encoding='utf-8')
    with tarfile.open(rel / f'{pkg}.tar.gz', 'w:gz') as tf:
        tf.add(st, arcname=pkg)
    shutil.rmtree(st)
lines = []
for f in sorted(rel.iterdir()):
    if f.is_file() and f.name != 'SHA256SUMS.txt':
        h = hashlib.sha256(f.read_bytes()).hexdigest()
        lines.append(f'{h}  {f.name}')
(rel / 'SHA256SUMS.txt').write_text('\\n'.join(lines) + '\\n', encoding='utf-8')
",
        ])
        .arg(&rel_dir)
        .arg(bin())
        .output()
        .expect("prep mock release");
    assert_eq!(mock_prep.status.code(), Some(0));

    let formula_dir = dir.join("Formula");
    let render = Command::new("python3")
        .arg(root.join("addons/homebrew/render-formulas.py"))
        .args([
            "--repo",
            "samuraisatoshi/tlc-rs",
            "--tag",
            "v0.5.0",
            "--sums",
        ])
        .arg(rel_dir.join("SHA256SUMS.txt"))
        .arg("--out-dir")
        .arg(&formula_dir)
        .output()
        .expect("render-formulas");
    assert_eq!(
        render.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&render.stderr)
    );
    assert!(formula_dir.join("tlc-rs.rb").is_file());
    assert!(formula_dir.join("tlc-rs-addons.rb").is_file());

    if Command::new("ruby").arg("--version").output().is_ok() {
        for rb in ["tlc-rs.rb", "tlc-rs-addons.rb"] {
            let chk = Command::new("ruby")
                .arg("-c")
                .arg(formula_dir.join(rb))
                .output()
                .expect("ruby -c");
            assert_eq!(chk.status.code(), Some(0));
        }
    }

    let base_url = format!("file://{}", rel_dir.display());
    let solo = Command::new("sh")
        .arg(rel_dir.join("install.sh"))
        .args(["--version", "v0.5.0", "--prefix"])
        .arg(&prefix_only)
        .env("TLCRS_RELEASE_BASE_URL", &base_url)
        .env("HOME", &fake_home)
        .output()
        .expect("solo install");
    assert_eq!(
        solo.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&solo.stderr)
    );
    assert!(prefix_only.join("bin/tlc-rs").is_file());
    assert!(!fake_home.join(".grok").exists());

    let selected = Command::new("sh")
        .arg(rel_dir.join("install.sh"))
        .args(["--version", "v0.5.0", "--prefix"])
        .arg(&prefix_full)
        .args(["--host", "antigravity,grok"])
        .env("TLCRS_RELEASE_BASE_URL", &base_url)
        .env("HOME", &fake_home)
        .output()
        .expect("selected install");
    assert_eq!(
        selected.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&selected.stderr)
    );
    assert!(fake_home
        .join(".gemini/config/plugins/tlc-rs/plugin.json")
        .is_file());
    assert!(fake_home.join(".grok/plugins/tlc-rs/plugin.json").is_file());
    assert!(!fake_home.join(".hermes/plugins/tlc-rs").exists());

    let rm_grok = Command::new("python3")
        .arg(prefix_full.join("bin/tlc-rs-plugin"))
        .args(["uninstall", "grok"])
        .env("HOME", &fake_home)
        .output()
        .expect("uninstall grok");
    assert_eq!(rm_grok.status.code(), Some(0));
    assert!(!fake_home.join(".grok/plugins/tlc-rs").exists());

    fs::write(
        rel_dir.join("SHA256SUMS.txt"),
        "0000000000000000000000000000000000000000000000000000000000000000  bad\n",
    )
    .expect("tamper sums");
    let tampered = Command::new("sh")
        .arg(rel_dir.join("install.sh"))
        .args(["--version", "v0.5.0", "--prefix"])
        .arg(dir.join("prefix-bad"))
        .env("TLCRS_RELEASE_BASE_URL", &base_url)
        .env("HOME", &fake_home)
        .output()
        .expect("tampered install");
    assert_ne!(tampered.status.code(), Some(0));

    let _ = fs::remove_dir_all(&dir);
}
