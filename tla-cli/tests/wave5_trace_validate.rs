use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

fn temp_dir(tag: &str) -> PathBuf {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("tlcrs-w5-tv-{tag}-{}-{}", std::process::id(), id));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_tlc-rs")
}

fn run_cli(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(bin()).args(args).output().expect("run tlc-rs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn write_counter_spec(dir: &Path) -> (PathBuf, PathBuf) {
    let tla = dir.join("Counter.tla");
    let cfg = dir.join("Counter.cfg");
    fs::write(
        &tla,
        "---- MODULE Counter ----\n\
         EXTENDS Naturals\n\
         VARIABLE x\n\
         \\* @domain x CounterValue\n\
         Init == x = 0\n\
         Inc == x < 3 /\\ x' = x + 1\n\
         Reset == x > 0 /\\ x' = 0\n\
         Next == Inc \\/ Reset\n\
         InvBound == x <= 3\n\
         ====\n",
    )
    .expect("write Counter.tla");
    fs::write(&cfg, "INIT Init\nNEXT Next\nINVARIANT InvBound\n").expect("write Counter.cfg");
    (tla, cfg)
}

fn write_nondet_spec(dir: &Path) -> (PathBuf, PathBuf) {
    let tla = dir.join("Nondet.tla");
    let cfg = dir.join("Nondet.cfg");
    fs::write(
        &tla,
        "---- MODULE Nondet ----\n\
         EXTENDS Naturals\n\
         VARIABLE x\n\
         Init == x \\in 0..5\n\
         Step == x' \\in 0..5\n\
         Next == Step\n\
         Inv == x >= 0\n\
         ====\n",
    )
    .expect("write Nondet.tla");
    fs::write(&cfg, "INIT Init\nNEXT Next\nINVARIANT Inv\n").expect("write Nondet.cfg");
    (tla, cfg)
}

fn write_temporal_spec(dir: &Path) -> (PathBuf, PathBuf) {
    let tla = dir.join("TempSpec.tla");
    let cfg = dir.join("TempSpec.cfg");
    fs::write(
        &tla,
        "---- MODULE TempSpec ----\n\
         EXTENDS Naturals\n\
         VARIABLE x\n\
         Init == x = 0\n\
         Next == x' = IF x < 1 THEN 1 ELSE 0\n\
         Spec == Init /\\ [][Next]_x /\\ WF_x(Next)\n\
         EventuallyOne == <>(x = 1)\n\
         ====\n",
    )
    .expect("write TempSpec.tla");
    fs::write(
        &cfg,
        "SPECIFICATION Spec\nPROPERTY EventuallyOne\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write TempSpec.cfg");
    (tla, cfg)
}

#[test]
fn replays_native_tlcrs_trace_v1_directly_without_map() {
    let dir = temp_dir("native");
    let tla = dir.join("BugCounter.tla");
    let cfg = dir.join("BugCounter.cfg");
    fs::write(
        &tla,
        "---- MODULE BugCounter ----\n\
         EXTENDS Naturals\n\
         VARIABLE x\n\
         Init == x = 0\n\
         Inc == x < 3 /\\ x' = x + 1\n\
         Next == Inc\n\
         InvSmall == x < 2\n\
         ====\n",
    )
    .expect("write BugCounter.tla");
    fs::write(&cfg, "INIT Init\nNEXT Next\nINVARIANT InvSmall\n").expect("write BugCounter.cfg");

    let trace_path = dir.join("native.json");
    let (rc_gen, _out_gen, _err_gen) = run_cli(&[
        "--tlcrs-trace-json",
        trace_path.to_str().expect("trace path"),
        "-config",
        cfg.to_str().expect("cfg path"),
        tla.to_str().expect("tla path"),
    ]);
    assert_eq!(rc_gen, 12, "BugCounter violates InvSmall");

    let ok_cfg = dir.join("OkCounter.cfg");
    fs::write(&ok_cfg, "INIT Init\nNEXT Next\n").expect("write OkCounter.cfg");
    let (rc, stdout, stderr) = run_cli(&[
        "--tlcrs-trace-validate",
        trace_path.to_str().expect("trace path"),
        "-config",
        ok_cfg.to_str().expect("ok cfg"),
        tla.to_str().expect("tla path"),
    ]);
    assert_eq!(rc, 0, "stderr={stderr} stdout={stdout}");
    assert!(
        stdout.contains("\"verdict\":\"TRACE_VALID_PREFIX\""),
        "{stdout}"
    );
    assert!(stdout.contains("\"proof\":\"no\""), "{stdout}");
    assert!(
        stdout.contains("\"trace_format\":\"tlcrs.trace.v1\""),
        "{stdout}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn map_init_and_mapped_jsonl_valid_invalid_and_reordered() {
    let dir = temp_dir("mapped");
    let (tla, cfg) = write_counter_spec(&dir);
    let init_map = dir.join("init_map.json");
    let (rc_init, out_init, err_init) = run_cli(&[
        "--tlcrs-trace-map-init",
        init_map.to_str().expect("init map"),
        "-config",
        cfg.to_str().expect("cfg"),
        tla.to_str().expect("tla"),
    ]);
    assert_eq!(rc_init, 0, "stderr={err_init} stdout={out_init}");
    let init_text = fs::read_to_string(&init_map).expect("read init map");
    assert!(init_text.contains("\"schema\": \"tlcrs.trace_map.v1\""));
    assert!(init_text.contains("\"x\": \"x\""));
    assert!(init_text.contains("\"Inc\": \"Inc\""));
    assert!(init_text.contains("\"x\": \"CounterValue\""));

    let map_path = dir.join("map.json");
    fs::write(
        &map_path,
        "{\n\
           \"schema\": \"tlcrs.trace_map.v1\",\n\
           \"action_field\": \"op\",\n\
           \"seq_field\": \"seq\",\n\
           \"variables\": {\"cnt\": \"x\"},\n\
           \"actions\": {\"boot\": \"Init\", \"add\": \"Inc\", \"clr\": \"Reset\"},\n\
           \"dropped_fields\": [],\n\
           \"domain_concepts\": {},\n\
           \"max_silent_depth\": 0,\n\
           \"max_frontier\": 64\n\
         }\n",
    )
    .expect("write map");

    let valid_trace = dir.join("valid.jsonl");
    fs::write(
        &valid_trace,
        "{\"seq\":1,\"op\":\"boot\",\"cnt\":0}\n\
         {\"seq\":2,\"op\":\"add\",\"cnt\":1}\n\
         {\"seq\":3,\"op\":\"add\",\"cnt\":2}\n\
         {\"seq\":4,\"op\":\"clr\",\"cnt\":0}\n",
    )
    .expect("write valid trace");
    let (rc_ok, out_ok, err_ok) = run_cli(&[
        "--tlcrs-trace-validate",
        valid_trace.to_str().expect("valid"),
        "--tlcrs-trace-map",
        map_path.to_str().expect("map"),
        "-config",
        cfg.to_str().expect("cfg"),
        tla.to_str().expect("tla"),
    ]);
    assert_eq!(rc_ok, 0, "stderr={err_ok} stdout={out_ok}");
    assert!(out_ok.contains("\"verdict\":\"TRACE_VALID_PREFIX\""));
    assert!(out_ok.contains("\"proof\":\"no\""));
    assert!(
        out_ok.contains("ONTOLOGY_DOMAIN_DRIFT:dropped_concept:CounterValue"),
        "{out_ok}"
    );

    let bad_trace = dir.join("bad.jsonl");
    fs::write(
        &bad_trace,
        "{\"seq\":1,\"op\":\"boot\",\"cnt\":0}\n\
         {\"seq\":2,\"op\":\"add\",\"cnt\":2}\n",
    )
    .expect("write bad trace");
    let (rc_bad, out_bad, _) = run_cli(&[
        "--tlcrs-trace-validate",
        bad_trace.to_str().expect("bad"),
        "--tlcrs-trace-map",
        map_path.to_str().expect("map"),
        "-config",
        cfg.to_str().expect("cfg"),
        tla.to_str().expect("tla"),
    ]);
    assert_eq!(rc_bad, 15, "stdout={out_bad}");
    assert!(out_bad.contains("\"verdict\":\"TRACE_INVALID\""));
    assert!(out_bad.contains("\"guard_failures\":[{\"step\":1"));
    assert!(out_bad.contains("expected 2, got 1"), "{out_bad}");

    let reord_trace = dir.join("reordered.jsonl");
    fs::write(
        &reord_trace,
        "{\"seq\":2,\"op\":\"boot\",\"cnt\":0}\n\
         {\"seq\":1,\"op\":\"add\",\"cnt\":1}\n",
    )
    .expect("write reordered trace");
    let (rc_re, out_re, _) = run_cli(&[
        "--tlcrs-trace-validate",
        reord_trace.to_str().expect("reordered"),
        "--tlcrs-trace-map",
        map_path.to_str().expect("map"),
        "-config",
        cfg.to_str().expect("cfg"),
        tla.to_str().expect("tla"),
    ]);
    assert_eq!(rc_re, 16, "stdout={out_re}");
    assert!(out_re.contains("\"verdict\":\"TRACE_REORDERED_LOG\""));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn enforces_fail_closed_guards_for_unsound_vacuous_temporal_and_frontier_cap() {
    let dir = temp_dir("guards");
    let (tla, cfg) = write_counter_spec(&dir);

    let unsound_map = dir.join("unsound.json");
    fs::write(
        &unsound_map,
        "{\"schema\":\"tlcrs.trace_map.v1\",\"dropped_fields\":[\"x\"]}\n",
    )
    .expect("write unsound map");
    let trace2 = dir.join("two.jsonl");
    fs::write(
        &trace2,
        "{\"action\":\"Init\",\"x\":0}\n{\"action\":\"Inc\",\"x\":1}\n",
    )
    .expect("write two");
    let (rc_u, out_u, _) = run_cli(&[
        "--tlcrs-trace-validate",
        trace2.to_str().expect("trace2"),
        "--tlcrs-trace-map",
        unsound_map.to_str().expect("unsound"),
        "-config",
        cfg.to_str().expect("cfg"),
        tla.to_str().expect("tla"),
    ]);
    assert_eq!(rc_u, 2, "stdout={out_u}");
    assert!(out_u.contains("\"verdict\":\"TRACE_UNSOUND_PROJECTION\""));

    let one_line = dir.join("one.jsonl");
    fs::write(&one_line, "{\"action\":\"Init\",\"x\":0}\n").expect("write one");
    let (rc_v, out_v, _) = run_cli(&[
        "--tlcrs-trace-validate",
        one_line.to_str().expect("one"),
        "-config",
        cfg.to_str().expect("cfg"),
        tla.to_str().expect("tla"),
    ]);
    assert_eq!(rc_v, 5, "stdout={out_v}");
    assert!(out_v.contains("\"verdict\":\"TRACE_VACUOUS_COVERAGE\""));

    let (t_tla, t_cfg) = write_temporal_spec(&dir);
    let (rc_t, out_t, _) = run_cli(&[
        "--tlcrs-trace-validate",
        trace2.to_str().expect("trace2"),
        "-config",
        t_cfg.to_str().expect("t_cfg"),
        t_tla.to_str().expect("t_tla"),
    ]);
    assert_eq!(rc_t, 2, "stdout={out_t}");
    assert!(out_t.contains("\"verdict\":\"TRACE_TEMPORAL_UNSUPPORTED\""));

    let (n_tla, n_cfg) = write_nondet_spec(&dir);
    let cap_map = dir.join("cap.json");
    fs::write(
        &cap_map,
        "{\"schema\":\"tlcrs.trace_map.v1\",\"max_frontier\":1}\n",
    )
    .expect("write cap map");
    let impossible = dir.join("imp.jsonl");
    fs::write(&impossible, "{}\n{\"x\":99}\n").expect("write imp");
    let (rc_c, out_c, _) = run_cli(&[
        "--tlcrs-trace-validate",
        impossible.to_str().expect("imp"),
        "--tlcrs-trace-map",
        cap_map.to_str().expect("cap"),
        "-config",
        n_cfg.to_str().expect("n_cfg"),
        n_tla.to_str().expect("n_tla"),
    ]);
    assert_eq!(rc_c, 7, "stdout={out_c}");
    assert!(out_c.contains("\"verdict\":\"TRACE_INCONCLUSIVE_BOUNDED\""));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn persistent_mcp_batch_mode_validates_and_confines_paths() {
    let root = temp_dir("mcp");
    let root_canon = fs::canonicalize(&root).expect("canon root");
    let (tla, cfg) = write_counter_spec(&root_canon);
    let ok_file = root_canon.join("ok.jsonl");
    fs::write(
        &ok_file,
        "{\"action\":\"Init\",\"x\":0}\n{\"action\":\"Inc\",\"x\":1}\n",
    )
    .expect("write ok");

    let mut child = Command::new(bin())
        .args([
            "--tlcrs-mcp",
            "--tlcrs-mcp-mode",
            "readonly",
            "--tlcrs-mcp-root",
            root_canon.to_str().expect("root"),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn mcp");

    let mut stdin = child.stdin.take().expect("stdin");
    let stdout = child.stdout.take().expect("stdout");
    let mut reader = BufReader::new(stdout);
    let mut send = |line: &str| -> String {
        writeln!(stdin, "{line}").expect("write rpc");
        stdin.flush().expect("flush rpc");
        let mut resp = String::new();
        reader.read_line(&mut resp).expect("read rpc");
        resp
    };

    let list = send("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\"}");
    assert!(list.contains("tlcrs_trace_validate"), "{list}");
    assert!(list.contains("tlcrs_trace_validate_batch"), "{list}");

    let spec_name = tla.file_name().expect("tla name").to_string_lossy();
    let cfg_name = cfg.file_name().expect("cfg name").to_string_lossy();

    let single = send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_trace_validate\",\"arguments\":{{\"spec\":\"{spec_name}\",\"config\":\"{cfg_name}\",\"trace\":\"ok.jsonl\"}}}}}}"
    ));
    assert!(single.contains("TRACE_VALID_PREFIX"), "{single}");

    let escaped = send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_trace_validate\",\"arguments\":{{\"spec\":\"{spec_name}\",\"config\":\"{cfg_name}\",\"trace\":\"../escape.jsonl\"}}}}}}"
    ));
    assert!(
        escaped.contains("parent traversal") || escaped.contains("isError\":true"),
        "{escaped}"
    );

    let batch = send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_trace_validate_batch\",\"arguments\":{{\"spec\":\"{spec_name}\",\"config\":\"{cfg_name}\",\"traces\":[\"ok.jsonl\",{{\"trace_jsonl\":\"{{\\\"seq\\\":1,\\\"action\\\":\\\"Init\\\",\\\"x\\\":0}}\\n{{\\\"seq\\\":2,\\\"action\\\":\\\"Inc\\\",\\\"x\\\":9}}\\n\"}},{{\"trace_jsonl\":\"{{\\\"seq\\\":5,\\\"action\\\":\\\"Init\\\",\\\"x\\\":0}}\\n{{\\\"seq\\\":1,\\\"action\\\":\\\"Inc\\\",\\\"x\\\":1}}\\n\"}}]}}}}}}"
    ));
    assert!(batch.contains("\\\"count\\\":3"), "{batch}");
    assert!(batch.contains("\\\"all_ok\\\":false"), "{batch}");
    assert!(batch.contains("TRACE_VALID_PREFIX"), "{batch}");
    assert!(batch.contains("TRACE_INVALID"), "{batch}");
    assert!(batch.contains("TRACE_REORDERED_LOG"), "{batch}");

    drop(stdin);
    let _ = child.wait();
    let _ = fs::remove_dir_all(&root);
}
