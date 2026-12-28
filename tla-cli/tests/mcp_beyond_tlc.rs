use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_tlc-rs"))
}

fn temp_dir(label: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("tlcrs-mcp-btlc-{label}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

fn write_spec(dir: &Path, name: &str, tla: &str, cfg: &str) -> PathBuf {
    let p = dir.join(format!("{name}.tla"));
    fs::write(&p, tla).expect("write tla");
    fs::write(dir.join(format!("{name}.cfg")), cfg).expect("write cfg");
    p
}

fn json_path(path: &Path) -> String {
    path.display().to_string().replace('\\', "\\\\")
}

#[test]
fn mcp_exposes_seven_tools_and_tlcrs_ontology_check_respects_readonly_and_confinement() {
    let dir = temp_dir("ontology-mcp");
    fs::write(
        dir.join("AbstractOnt.tla"),
        "---- MODULE AbstractOnt ----\nEXTENDS Integers\nVARIABLE a\nInit == a = 0\nNext == a' = a\n====\n",
    )
    .expect("write abstract");
    let clean = write_spec(
        &dir,
        "CleanOnt",
        "---- MODULE CleanOnt ----\nEXTENDS Integers\nVARIABLE x\nAbs == INSTANCE AbstractOnt WITH a <- x\nInit == x = 0\nNext == x' = 1 - x\nTypeOK == x \\in {0, 1}\n====\n",
        "INIT Init\nNEXT Next\nINVARIANT TypeOK\nCHECK_DEADLOCK FALSE\n",
    );
    let gap = write_spec(
        &dir,
        "GapOnt",
        "---- MODULE GapOnt ----\nVARIABLES x, orphan\nInit == x = 0 /\\ orphan = 0\nNext == x' = x /\\ orphan' = orphan\n====\n",
        "INIT Init\nNEXT Next\n",
    );

    let mut ro = Command::new(bin())
        .args([
            "--tlcrs-mcp",
            "--tlcrs-mcp-mode",
            "readonly",
            "--tlcrs-mcp-root",
        ])
        .arg(&dir)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn readonly mcp");
    let mut stdin = ro.stdin.take().expect("stdin");
    let mut stdout = BufReader::new(ro.stdout.take().expect("stdout"));
    let mut call = |req: &str| -> String {
        writeln!(stdin, "{req}").expect("write");
        stdin.flush().expect("flush");
        let mut line = String::new();
        stdout.read_line(&mut line).expect("read");
        line
    };

    let list = call("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\"}");
    for tool in [
        "tlcrs_sany_check",
        "tlcrs_spec_audit",
        "tlcrs_ontology_check",
        "tlcrs_pcal_translate",
        "tlcrs_check_run",
        "tlcrs_runs_query",
        "tlcrs_runs_control",
    ] {
        assert!(list.contains(tool), "missing {tool}: {list}");
    }
    for marker in ["-+->", "cdot", "SYMMETRY", "\\\\EE", "Reals"] {
        assert!(list.contains(marker), "missing {marker} in schema: {list}");
    }

    let ok_res = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_ontology_check\",\"arguments\":{{\"spec\":\"{}\"}}}}}}",
        json_path(&clean)
    ));
    assert!(ok_res.contains("\"isError\":false"), "{ok_res}");
    assert!(ok_res.contains("ONTOLOGY_OK"), "{ok_res}");
    assert!(ok_res.contains("\\\"proof\\\":false"), "{ok_res}");

    let gap_res = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_ontology_check\",\"arguments\":{{\"spec\":\"{}\"}}}}}}",
        json_path(&gap)
    ));
    assert!(gap_res.contains("\"isError\":false"), "{gap_res}");
    assert!(gap_res.contains("ONTOLOGY_GAPS"), "{gap_res}");
    assert!(gap_res.contains("\\\"exit\\\":6"), "{gap_res}");
    assert!(gap_res.contains("\\\"proof\\\":false"), "{gap_res}");

    let ro_export = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_ontology_check\",\"arguments\":{{\"spec\":\"{}\",\"lean_out\":\"out.lean\"}}}}}}",
        json_path(&clean)
    ));
    assert!(ro_export.contains("-32602"), "{ro_export}");

    let escape = call(
        "{\"jsonrpc\":\"2.0\",\"id\":5,\"method\":\"tools/call\",\"params\":{\"name\":\"tlcrs_ontology_check\",\"arguments\":{\"spec\":\"../escape.tla\"}}}",
    );
    assert!(escape.contains("-32602"), "{escape}");

    let flag_inj = call(
        "{\"jsonrpc\":\"2.0\",\"id\":6,\"method\":\"tools/call\",\"params\":{\"name\":\"tlcrs_ontology_check\",\"arguments\":{\"spec\":\"--tlcrs-audit\"}}}",
    );
    assert!(flag_inj.contains("-32602"), "{flag_inj}");

    drop(stdin);
    assert!(ro.wait().expect("wait ro").success());

    let mut full = Command::new(bin())
        .args([
            "--tlcrs-mcp",
            "--tlcrs-mcp-mode",
            "full",
            "--tlcrs-mcp-root",
        ])
        .arg(&dir)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn full mcp");
    let mut f_in = full.stdin.take().expect("stdin");
    let mut f_out = BufReader::new(full.stdout.take().expect("stdout"));
    let ttl = dir.join("CleanOnt.ttl");
    let lean = dir.join("CleanOnt.lean");
    writeln!(
        f_in,
        "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_ontology_check\",\"arguments\":{{\"spec\":\"{}\",\"turtle_out\":\"{}\",\"lean_out\":\"{}\"}}}}}}",
        json_path(&clean),
        json_path(&ttl),
        json_path(&lean)
    )
    .expect("write");
    f_in.flush().expect("flush");
    let mut resp = String::new();
    f_out.read_line(&mut resp).expect("read");
    assert!(resp.contains("ONTOLOGY_OK"), "{resp}");
    assert!(ttl.is_file(), "expected turtle export");
    assert!(lean.is_file(), "expected lean export");

    drop(f_in);
    assert!(full.wait().expect("wait full").success());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn mcp_check_run_executes_ext_and_machine_closure_flags() {
    let dir = temp_dir("ext-closure-mcp");
    let cdot = write_spec(
        &dir,
        "CdotMcp",
        "---- MODULE CdotMcp ----\nEXTENDS Naturals\nVARIABLE x\nInc == x' = x + 1\nInit == x = 0\nNext == (x < 4 /\\ (Inc \\cdot Inc)) \\/ (x = 4 /\\ UNCHANGED x)\nInv == x \\in {0, 2, 4}\n====\n",
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    );
    let non_mc = write_spec(
        &dir,
        "NonMcMcp",
        "---- MODULE NonMcMcp ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x = 0 /\\ x' = 1\nSpec == Init /\\ [][Next]_x /\\ <>(x = 99)\n====\n",
        "SPECIFICATION Spec\nCHECK_DEADLOCK FALSE\n",
    );

    let mut child = Command::new(bin())
        .args([
            "--tlcrs-mcp",
            "--tlcrs-mcp-mode",
            "readonly",
            "--tlcrs-mcp-root",
        ])
        .arg(&dir)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn mcp");
    let mut stdin = child.stdin.take().expect("stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("stdout"));
    let mut call = |req: &str| -> String {
        writeln!(stdin, "{req}").expect("write");
        stdin.flush().expect("flush");
        let mut line = String::new();
        stdout.read_line(&mut line).expect("read");
        line
    };

    let cdot_res = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_check_run\",\"arguments\":{{\"spec\":\"{}\",\"ext\":true,\"workers\":1}}}}}}",
        json_path(&cdot)
    ));
    assert!(cdot_res.contains("VALID_EXHAUSTIVE"), "{cdot_res}");
    assert!(cdot_res.contains("\\\"proof\\\":true"), "{cdot_res}");
    assert!(cdot_res.contains("\\\"exit\\\":0"), "{cdot_res}");

    let mc_res = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_check_run\",\"arguments\":{{\"spec\":\"{}\",\"check_machine_closure\":true,\"workers\":1}}}}}}",
        json_path(&non_mc)
    ));
    assert!(mc_res.contains("\\\"exit\\\":13"), "{mc_res}");
    assert!(mc_res.contains("\\\"proof\\\":false"), "{mc_res}");

    drop(stdin);
    assert!(child.wait().expect("wait").success());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn llm_5w2h_and_coach_emit_opt_in_hints_while_preserving_replay_command() {
    let dir = temp_dir("ext-hints");
    let cdot = write_spec(
        &dir,
        "CdotHint",
        "---- MODULE CdotHint ----\nEXTENDS Naturals\nVARIABLE x\nInc == x' = x + 1\nInit == x = 0\nNext == (x < 4 /\\ (Inc \\cdot Inc)) \\/ (x = 4 /\\ UNCHANGED x)\nInv == x \\in {0, 2, 4}\n====\n",
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    );
    let act_eq = write_spec(
        &dir,
        "ActEqHint",
        "---- MODULE ActEqHint ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nInc == x = 0 /\\ x' = 1\nLoop == x = 1 /\\ x' = 1\nNext == Inc \\/ Loop\nSpec == Init /\\ [][Next]_x /\\ WF_x(Inc)\nProp == <><<Inc>>_x\n====\n",
        "SPECIFICATION Spec\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n",
    );
    let sym = write_spec(
        &dir,
        "SymHint",
        "---- MODULE SymHint ----\nEXTENDS Integers, TLC\nCONSTANTS a, b\nS == {a, b}\nSym == Permutations(S)\nOther(n) == CHOOSE x \\in S \\ {n} : TRUE\nVARIABLES x, y\nInit == x \\in S /\\ y = 0\nN2 == \\/ (y = 0 /\\ y' = 1 /\\ x' = x) \\/ (y = 1 /\\ y' = 0 /\\ x' = x) \\/ (y = 1 /\\ y' = 0 /\\ x' = Other(x))\nSpec2 == Init /\\ [][N2]_<<x, y>> /\\ WF_<<x, y>>(N2)\nProp1 == <>[][x' = x]_<<x, y>>\n====\n",
        "CONSTANTS a = a\nb = b\nSYMMETRY Sym\nSPECIFICATION Spec2\nPROPERTY Prop1\n",
    );

    let cdot_trace = dir.join("cdot.json");
    let cdot_out = Command::new(bin())
        .current_dir(&dir)
        .args([
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
            "--tlcrs-llm",
            &format!("--tlcrs-trace-json={}", cdot_trace.display()),
            "-workers",
            "1",
            "-fp",
            "0",
            "-seed",
            "1",
            &cdot.display().to_string(),
        ])
        .output()
        .expect("cdot hint");
    assert_eq!(cdot_out.status.code(), Some(75));
    let cdot_txt = String::from_utf8_lossy(&cdot_out.stdout);
    assert!(
        cdot_txt.contains("Opt-in fix: re-run with --tlcrs-ext (2B)"),
        "{cdot_txt}"
    );
    let trace_json = fs::read_to_string(&cdot_trace).expect("read trace");
    assert!(
        trace_json.contains("\"replay_command\": \"tlc-rs -workers 1 "),
        "{trace_json}"
    );

    let coach_out = Command::new(bin())
        .current_dir(&dir)
        .args([
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
            "--tlcrs-explain=human",
            "-workers",
            "1",
            "-fp",
            "0",
            "-seed",
            "1",
            &cdot.display().to_string(),
        ])
        .output()
        .expect("coach cdot");
    let coach_txt = String::from_utf8_lossy(&coach_out.stdout);
    assert!(
        coach_txt.contains("Opt-in fix: re-run with --tlcrs-ext (2B)"),
        "{coach_txt}"
    );

    let act_out = Command::new(bin())
        .current_dir(&dir)
        .args([
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
            "--tlcrs-llm",
            "-workers",
            "1",
            "-fp",
            "0",
            "-seed",
            "1",
            &act_eq.display().to_string(),
        ])
        .output()
        .expect("act eq hint");
    let act_txt = String::from_utf8_lossy(&act_out.stdout);
    assert!(
        act_txt.contains("Opt-in fix: re-run with --tlcrs-ext (1C)"),
        "{act_txt}"
    );

    let sym_out = Command::new(bin())
        .current_dir(&dir)
        .args([
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
            "--tlcrs-llm",
            "-workers",
            "1",
            "-fp",
            "0",
            "-seed",
            "1",
            &sym.display().to_string(),
        ])
        .output()
        .expect("sym hint");
    let sym_txt = String::from_utf8_lossy(&sym_out.stdout);
    assert!(
        sym_txt.contains("Opt-in fix: re-run with --tlcrs-ext (2C)"),
        "{sym_txt}"
    );

    let wp = write_spec(
        &dir,
        "WpHint",
        "---- MODULE WpHint ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == (x < 3 /\\ x' = x + 1) \\/ (x = 3 /\\ x' = 3)\nProp == [](x < 2) -+-> [](x < 3)\n====\n",
        "INIT Init\nNEXT Next\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n",
    );
    let reorder = write_spec(
        &dir,
        "ReorderHint",
        "---- MODULE ReorderHint ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x < 2 /\\ x' > x /\\ x' = x + 1\nInv == x \\in 0..2\n====\n",
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    );
    let big_reals = write_spec(
        &dir,
        "BigRealsHint",
        "---- MODULE BigRealsHint ----\nEXTENDS Reals\nVARIABLE x\nInit == x = 1\nNext == x' = x\nInv == (1 / 3) + (1 / 6) = 1 / 2\n====\n",
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    );

    for (spec_path, expected) in [
        (
            &wp,
            "Opt-in fix: if using -+-> or \\EE, re-run with --tlcrs-ext (2A/3A).",
        ),
        (
            &reorder,
            "Opt-in fix: reorder primed conjuncts or re-run with --tlcrs-ext (1A).",
        ),
        (
            &big_reals,
            "Opt-in fix: re-run with --tlcrs-ext (3B) for exact Reals rationals.",
        ),
    ] {
        let out = Command::new(bin())
            .current_dir(&dir)
            .args([
                "--tlcrs-ext=off",
                "--tlcrs-check-machine-closure=off",
                "--tlcrs-audit=off",
                "--tlcrs-llm",
                "-workers",
                "1",
                "-fp",
                "0",
                "-seed",
                "1",
                &spec_path.display().to_string(),
            ])
            .output()
            .expect("hint");
        let txt = String::from_utf8_lossy(&out.stdout);
        assert!(txt.contains(expected), "{}: {txt}", spec_path.display());
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn help_llm_resolves_beyond_tlc_synonyms() {
    let cases = [
        ("while-plus", "--tlcrs-ext"),
        ("composition", "--tlcrs-ext"),
        ("cdot", "--tlcrs-ext"),
        ("symmetry", "--tlcrs-ext"),
        ("refinement", "--tlcrs-ext"),
        ("rationals", "--tlcrs-ext"),
        ("reordering", "--tlcrs-ext"),
        ("machine-closure", "--tlcrs-check-machine-closure"),
        ("closure", "--tlcrs-check-machine-closure"),
        ("quality", "--tlcrs-audit"),
        ("weak", "--tlcrs-audit"),
        ("linter", "--tlcrs-audit"),
        ("directives", "cfg-guide"),
        ("cfg-directives", "cfg-guide"),
        ("authoring", "pluscal-guide"),
        ("fair-algorithm", "pluscal-guide"),
        ("extensions", "beyond-tlc"),
        ("tracks", "beyond-tlc"),
        ("scorecard", "beyond-tlc"),
    ];
    for (syn, topic) in cases {
        let by_syn = Command::new(bin())
            .args(["--help-llm", syn])
            .output()
            .expect("syn");
        let by_topic = Command::new(bin())
            .args([topic, "-h"])
            .output()
            .expect("topic");
        assert_eq!(
            by_syn.status.code(),
            Some(0),
            "{syn}: {}",
            String::from_utf8_lossy(&by_syn.stderr)
        );
        assert_eq!(
            by_syn.stdout, by_topic.stdout,
            "synonym '{syn}' did not match topic '{topic}'"
        );
    }
    for guide in ["cfg-guide", "pluscal-guide", "beyond-tlc"] {
        let out = Command::new(bin())
            .args(["--help-llm", guide])
            .output()
            .expect("guide");
        assert_eq!(out.status.code(), Some(0));
        let txt = String::from_utf8_lossy(&out.stdout);
        assert!(txt.contains("WHO=llm-agent"), "{guide}: {txt}");
        assert!(
            txt.lines()
                .last()
                .is_some_and(|l| l.starts_with("seal: sha256:")),
            "{guide}: {txt}"
        );
    }
}
