use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use tla_cli::trace_json::{parse_trace_jsonl_bytes, TraceParseLimits};
use tla_cli::trace_map::parse_trace_map_bytes;

static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

fn temp_dir(tag: &str) -> PathBuf {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("tlcrs-w5-tf-{tag}-{}-{}", std::process::id(), id));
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
         Helper == x <= 5\n\
         InvHelper == Helper\n\
         Init == x = 0\n\
         Inc == x < 5 /\\ x' = x + 1\n\
         Next == Inc\n\
         ====\n",
    )
    .expect("write Counter.tla");
    fs::write(&cfg, "INIT Init\nNEXT Next\nINVARIANT InvHelper\n").expect("write Counter.cfg");
    (tla, cfg)
}

fn next_u64(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

#[test]
fn fuzz_500_adversarial_jsonl_and_map_inputs_never_panic() {
    let limits = TraceParseLimits::default();
    let mut rng = 0x5EED_CAFE_u64;
    let alphabet: &[u8] = b"{}[],:\"\'\\0123456789-+.eEtfnruab\n\r\t \xff\xfe\x00\x07";
    let fixed_bad: &[&[u8]] = &[
        b"{\"a\":1,\"a\":2}",
        b"{\"x\":{\"k\":1,\"k\":2}}",
        b"{\"s\":\"\\uD800\"}",
        b"{\"s\":\"\\uDC00\"}",
        b"{\"s\":\"\x01\"}",
        b"{\"n\":170141183460469231731687303715884105728}",
        b"{\"n\":-170141183460469231731687303715884105729}",
        b"{\"n\":1e500}",
        b"{\"n\":1e-500}",
        b"{\"bad\":\xff}",
        b"[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[0]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]",
    ];

    for sample in fixed_bad {
        assert!(parse_trace_jsonl_bytes(sample, limits).is_err());
        assert!(parse_trace_map_bytes(sample, limits).is_err());
    }

    for i in 0..500usize {
        let len = (next_u64(&mut rng) % 160) as usize + 1;
        let mut buf = Vec::with_capacity(len);
        for _ in 0..len {
            let idx = (next_u64(&mut rng) as usize) % alphabet.len();
            buf.push(alphabet[idx]);
        }
        let _ = parse_trace_jsonl_bytes(&buf, limits);
        let _ = parse_trace_map_bytes(&buf, limits);
        if i % 50 == 0 {
            let deep = format!("{}{{\"x\":1}}{}", "[".repeat(40), "]".repeat(40));
            assert!(parse_trace_jsonl_bytes(deep.as_bytes(), limits).is_err());
            assert!(parse_trace_map_bytes(deep.as_bytes(), limits).is_err());
        }
    }
}

#[test]
fn validates_multi_language_go_ts_py_rust_traces_and_batch_mcp() {
    let dir = temp_dir("multilang");
    let root = fs::canonicalize(&dir).expect("canon");
    let (tla, cfg) = write_counter_spec(&root);

    let cases = [
        (
            "go",
            "op",
            "seq_num",
            "count_val",
            "advance",
            "{\"seq_num\":1,\"op\":\"start\",\"count_val\":0}\n{\"seq_num\":2,\"op\":\"advance\",\"count_val\":1}\n",
        ),
        (
            "ts",
            "eventType",
            "tick",
            "counterState",
            "increment",
            "{\"tick\":10,\"eventType\":\"init\",\"counterState\":0}\n{\"tick\":11,\"eventType\":\"increment\",\"counterState\":1}\n",
        ),
        (
            "py",
            "evt",
            "idx",
            "current_x",
            "step_up",
            "{\"idx\":0,\"evt\":\"boot\",\"current_x\":0}\n{\"idx\":1,\"evt\":\"step_up\",\"current_x\":1}\n",
        ),
        (
            "rs",
            "kind",
            "seq",
            "val",
            "inc",
            "{\"seq\":1,\"kind\":\"init\",\"val\":0}\n{\"seq\":2,\"kind\":\"inc\",\"val\":1}\n",
        ),
    ];

    for (lang, af, sf, vf, act_name, trace_text) in cases {
        let map_p = root.join(format!("{lang}.map.json"));
        let tr_p = root.join(format!("{lang}.jsonl"));
        let init_name = match lang {
            "go" => "start",
            "py" => "boot",
            _ => "init",
        };
        fs::write(
            &map_p,
            format!(
                "{{\"schema\":\"tlcrs.trace_map.v1\",\"action_field\":\"{af}\",\"seq_field\":\"{sf}\",\"variables\":{{\"{vf}\":\"x\"}},\"actions\":{{\"{init_name}\":\"Init\",\"{act_name}\":\"Inc\"}}}}\n"
            ),
        )
        .expect("write map");
        fs::write(&tr_p, trace_text).expect("write trace");

        let (rc, stdout, stderr) = run_cli(&[
            "--tlcrs-trace-validate",
            tr_p.to_str().expect("trace"),
            "--tlcrs-trace-map",
            map_p.to_str().expect("map"),
            "-config",
            cfg.to_str().expect("cfg"),
            tla.to_str().expect("tla"),
        ]);
        assert_eq!(rc, 0, "lang={lang} stderr={stderr} stdout={stdout}");
        assert!(
            stdout.contains("TRACE_VALID_PREFIX"),
            "lang={lang} {stdout}"
        );
        assert!(stdout.contains("\"proof\":\"no\""), "lang={lang} {stdout}");
    }

    let mut child = Command::new(bin())
        .args([
            "--tlcrs-mcp",
            "--tlcrs-mcp-mode",
            "readonly",
            "--tlcrs-mcp-root",
            root.to_str().expect("root"),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn mcp");
    let mut stdin = child.stdin.take().expect("stdin");
    let mut reader = BufReader::new(child.stdout.take().expect("stdout"));
    let req = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"tlcrs_trace_validate_batch\",\"arguments\":{\"spec\":\"Counter.tla\",\"config\":\"Counter.cfg\",\"trace_map\":\"rs.map.json\",\"traces\":[\"rs.jsonl\",{\"trace_jsonl\":\"{\\\"seq\\\":1,\\\"kind\\\":\\\"init\\\",\\\"val\\\":0}\\n{\\\"seq\\\":2,\\\"kind\\\":\\\"inc\\\",\\\"val\\\":1}\\n{\\\"seq\\\":3,\\\"kind\\\":\\\"inc\\\",\\\"val\\\":2}\\n\"}]}}}";
    writeln!(stdin, "{req}").expect("write");
    stdin.flush().expect("flush");
    let mut resp = String::new();
    reader.read_line(&mut resp).expect("read");
    assert!(resp.contains("\\\"count\\\":2"), "{resp}");
    assert!(resp.contains("\\\"all_ok\\\":true"), "{resp}");
    drop(stdin);
    let _ = child.wait();
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn transitive_invariant_projection_and_silent_step_depth_caps() {
    let dir = temp_dir("silent");
    let (tla, cfg) = write_counter_spec(&dir);

    let unsound_map = dir.join("unsound.json");
    fs::write(
        &unsound_map,
        "{\"schema\":\"tlcrs.trace_map.v1\",\"dropped_fields\":[\"x\"]}\n",
    )
    .expect("write unsound map");
    let tr = dir.join("tr.jsonl");
    fs::write(
        &tr,
        "{\"action\":\"Init\",\"x\":0}\n{\"action\":\"Inc\",\"x\":1}\n",
    )
    .expect("write tr");
    let (rc_u, out_u, _) = run_cli(&[
        "--tlcrs-trace-validate",
        tr.to_str().expect("tr"),
        "--tlcrs-trace-map",
        unsound_map.to_str().expect("unsound"),
        "-config",
        cfg.to_str().expect("cfg"),
        tla.to_str().expect("tla"),
    ]);
    assert_eq!(rc_u, 2, "{out_u}");
    assert!(out_u.contains("TRACE_UNSOUND_PROJECTION"), "{out_u}");

    let silent_map = dir.join("silent.json");
    fs::write(
        &silent_map,
        "{\"schema\":\"tlcrs.trace_map.v1\",\"max_silent_depth\":2}\n",
    )
    .expect("write silent map");

    let skip1 = dir.join("skip1.jsonl");
    fs::write(&skip1, "{\"x\":0}\n{\"x\":2}\n").expect("write skip1");
    let (rc_s1, out_s1, _) = run_cli(&[
        "--tlcrs-trace-validate",
        skip1.to_str().expect("skip1"),
        "--tlcrs-trace-map",
        silent_map.to_str().expect("silent"),
        "-config",
        cfg.to_str().expect("cfg"),
        tla.to_str().expect("tla"),
    ]);
    assert_eq!(rc_s1, 0, "{out_s1}");
    assert!(out_s1.contains("TRACE_VALID_PREFIX"), "{out_s1}");

    let skip3 = dir.join("skip3.jsonl");
    fs::write(&skip3, "{\"x\":0}\n{\"x\":4}\n").expect("write skip3");
    let (rc_s3, out_s3, _) = run_cli(&[
        "--tlcrs-trace-validate",
        skip3.to_str().expect("skip3"),
        "--tlcrs-trace-map",
        silent_map.to_str().expect("silent"),
        "-config",
        cfg.to_str().expect("cfg"),
        tla.to_str().expect("tla"),
    ]);
    assert_eq!(rc_s3, 15, "{out_s3}");
    assert!(out_s3.contains("TRACE_INVALID"), "{out_s3}");
    let _ = fs::remove_dir_all(&dir);
}
