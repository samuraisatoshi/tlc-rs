use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use tla_cli::mcp::policy::{
    resolve_trace_input_paths, verify_regular_trace_inputs, McpMode, McpPolicy,
};
use tla_cli::trace_json::{
    parse_json_value, parse_trace_jsonl_bytes, TraceInputFormat, TraceJsonError, TraceJsonVal,
    TraceParseLimits,
};
use tla_cli::trace_map::{parse_trace_map_bytes, TRACE_MAP_SCHEMA};

static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

fn temp_dir(tag: &str) -> PathBuf {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("tlcrs-w5-tj-{tag}-{}-{}", std::process::id(), id));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn parses_valid_jsonl_and_native_tlcrs_v1_deterministically() {
    let jsonl = b"{\"action\":\"Init\",\"x\":0}\n\n{\"action\":\"Inc\",\"x\":1}\r\n";
    let parsed_a = parse_trace_jsonl_bytes(jsonl, TraceParseLimits::default()).expect("parse a");
    let parsed_b = parse_trace_jsonl_bytes(jsonl, TraceParseLimits::default()).expect("parse b");
    assert_eq!(parsed_a.format, TraceInputFormat::Jsonl);
    assert_eq!(parsed_a.records.len(), 2);
    assert_eq!(parsed_a.records[0].line, 1);
    assert_eq!(parsed_a.records[1].line, 3);
    assert_eq!(parsed_a.sha256, parsed_b.sha256);
    assert_eq!(parsed_a.sha256.len(), 64);

    let native = br#"{
        "schema": "tlcrs.trace.v1",
        "trace": [
            {"index": 1, "action": "Init", "state": {"x": 0}},
            {"index": 2, "action": "Step", "state": {"x": 1}}
        ]
    }"#;
    let parsed_native =
        parse_trace_jsonl_bytes(native, TraceParseLimits::default()).expect("parse native");
    assert_eq!(parsed_native.format, TraceInputFormat::NativeTlcrsV1);
    assert_eq!(parsed_native.records.len(), 2);
}

#[test]
fn enforces_line_record_depth_key_array_and_string_caps() {
    let line_limits = TraceParseLimits {
        max_line_bytes: 12,
        ..TraceParseLimits::default()
    };
    assert!(matches!(
        parse_trace_jsonl_bytes(b"{\"action\":\"Init\"}", line_limits),
        Err(TraceJsonError::LineTooLong { line: 1, limit: 12 })
    ));

    let rec_limits = TraceParseLimits {
        max_records: 1,
        ..TraceParseLimits::default()
    };
    assert!(matches!(
        parse_trace_jsonl_bytes(b"{\"a\":1}\n{\"a\":2}\n", rec_limits),
        Err(TraceJsonError::TooManyRecords { limit: 1 })
    ));

    let depth_limits = TraceParseLimits {
        max_depth: 2,
        ..TraceParseLimits::default()
    };
    assert!(matches!(
        parse_json_value("[[[1]]]", 1, depth_limits),
        Err(TraceJsonError::DepthLimitExceeded { line: 1, limit: 2 })
    ));

    let key_limits = TraceParseLimits {
        max_object_keys: 1,
        ..TraceParseLimits::default()
    };
    assert!(matches!(
        parse_json_value("{\"a\":1,\"b\":2}", 1, key_limits),
        Err(TraceJsonError::ObjectKeyLimitExceeded { line: 1, limit: 1 })
    ));

    let arr_limits = TraceParseLimits {
        max_array_items: 2,
        ..TraceParseLimits::default()
    };
    assert!(matches!(
        parse_json_value("[1,2,3]", 1, arr_limits),
        Err(TraceJsonError::ArrayItemLimitExceeded { line: 1, limit: 2 })
    ));

    let str_limits = TraceParseLimits {
        max_string_bytes: 3,
        ..TraceParseLimits::default()
    };
    assert!(matches!(
        parse_json_value("\"abcd\"", 1, str_limits),
        Err(TraceJsonError::StringTooLong { line: 1, limit: 3 })
    ));
}

#[test]
fn rejects_invalid_utf8_and_duplicate_keys_fail_closed() {
    let bad_utf8 = b"{\"a\":1}\n\xff\xfe\n";
    assert!(matches!(
        parse_trace_jsonl_bytes(bad_utf8, TraceParseLimits::default()),
        Err(TraceJsonError::InvalidUtf8 { line: 2 })
    ));

    let dup_top = b"{\"a\":1,\"a\":2}\n";
    assert!(matches!(
        parse_trace_jsonl_bytes(dup_top, TraceParseLimits::default()),
        Err(TraceJsonError::DuplicateKey { line: 1, key }) if key == "a"
    ));

    let dup_nested = b"{\"outer\":{\"x\":1,\"x\":2}}\n";
    assert!(matches!(
        parse_trace_jsonl_bytes(dup_nested, TraceParseLimits::default()),
        Err(TraceJsonError::DuplicateKey { line: 1, key }) if key == "x"
    ));
}

#[test]
fn parses_exact_integers_and_rationals_and_rejects_bad_unicode_or_overflow() {
    let limits = TraceParseLimits::default();
    let max_s = i128::MAX.to_string();
    let min_s = i128::MIN.to_string();
    assert_eq!(
        parse_json_value(&max_s, 1, limits),
        Ok(TraceJsonVal::Int(i128::MAX))
    );
    assert_eq!(
        parse_json_value(&min_s, 1, limits),
        Ok(TraceJsonVal::Int(i128::MIN))
    );

    assert!(matches!(
        parse_json_value("170141183460469231731687303715884105728", 1, limits),
        Err(TraceJsonError::IntegerOutOfRange { .. })
    ));
    assert!(matches!(
        parse_json_value("-170141183460469231731687303715884105729", 1, limits),
        Err(TraceJsonError::IntegerOutOfRange { .. })
    ));
    assert!(matches!(
        parse_json_value("1e500", 1, limits),
        Err(TraceJsonError::NumericOutOfRange { .. })
    ));

    assert_eq!(
        parse_json_value("1.2", 1, limits),
        Ok(TraceJsonVal::Rational { num: 6, den: 5 })
    );
    assert_eq!(
        parse_json_value("-0.25", 1, limits),
        Ok(TraceJsonVal::Rational { num: -1, den: 4 })
    );
    assert_eq!(
        parse_json_value("1e-3", 1, limits),
        Ok(TraceJsonVal::Rational { num: 1, den: 1000 })
    );

    assert_eq!(
        parse_json_value("\"\\uD83D\\uDE00\"", 1, limits),
        Ok(TraceJsonVal::Str("\u{1F600}".to_string()))
    );
    assert!(matches!(
        parse_json_value("\"\\uD800\"", 1, limits),
        Err(TraceJsonError::Syntax { .. })
    ));
    assert!(matches!(
        parse_json_value("\"\\uDC00\"", 1, limits),
        Err(TraceJsonError::Syntax { .. })
    ));
    assert!(matches!(
        parse_json_value("\"a\nb\"", 1, limits),
        Err(TraceJsonError::Syntax { .. })
    ));
}

#[test]
fn validates_trace_map_schema_caps_unknown_keys_and_hash() {
    let raw = br#"{
        "schema": "tlcrs.trace_map.v1",
        "action_field": "op",
        "seq_field": "seq",
        "variables": {"count": "cnt"},
        "actions": {"inc": "Inc"},
        "dropped_fields": ["debug_note"],
        "domain_concepts": {"cnt": "Counter"},
        "max_silent_depth": 4,
        "max_frontier": 10000
    }"#;
    let map = parse_trace_map_bytes(raw, TraceParseLimits::default()).expect("valid map");
    assert_eq!(map.schema, TRACE_MAP_SCHEMA);
    assert_eq!(map.max_silent_depth, Some(4));
    assert_eq!(map.max_frontier, Some(10_000));
    assert_eq!(map.sha256.len(), 64);

    assert!(matches!(
        parse_trace_map_bytes(br#"{"schema":"tlcrs.trace_map.v1","max_silent_depth":5}"#, TraceParseLimits::default()),
        Err(TraceJsonError::InvalidMapField { field, .. }) if field == "max_silent_depth"
    ));
    assert!(matches!(
        parse_trace_map_bytes(br#"{"schema":"tlcrs.trace_map.v1","max_frontier":10001}"#, TraceParseLimits::default()),
        Err(TraceJsonError::InvalidMapField { field, .. }) if field == "max_frontier"
    ));
    assert!(matches!(
        parse_trace_map_bytes(br#"{"schema":"tlcrs.trace_map.v1","bogus":true}"#, TraceParseLimits::default()),
        Err(TraceJsonError::UnknownMapKey { key }) if key == "bogus"
    ));
    assert!(matches!(
        parse_trace_map_bytes(br#"{"schema":"tlcrs.trace_map.v1","schema":"tlcrs.trace_map.v1"}"#, TraceParseLimits::default()),
        Err(TraceJsonError::DuplicateKey { key, .. }) if key == "schema"
    ));
}

#[test]
fn routes_mcp_trace_and_map_paths_through_policy_confinement() {
    let root = temp_dir("root");
    let outside = temp_dir("outside");
    let root_canon = fs::canonicalize(&root).expect("canon root");
    let policy = McpPolicy {
        root: Some(root_canon.clone()),
        mode: McpMode::Readonly,
    };

    let trace_file = root_canon.join("run.jsonl");
    let map_file = root_canon.join("map.json");
    fs::write(&trace_file, "{\"action\":\"Init\"}\n").expect("write trace");
    fs::write(&map_file, "{\"schema\":\"tlcrs.trace_map.v1\"}\n").expect("write map");

    let (t_ok, m_ok) = resolve_trace_input_paths("run.jsonl", Some("map.json"), &policy)
        .expect("confined paths succeed");
    assert_eq!(t_ok, trace_file);
    assert_eq!(m_ok, Some(map_file));

    assert!(resolve_trace_input_paths("../outside.jsonl", None, &policy).is_err());
    assert!(resolve_trace_input_paths("-bad.jsonl", None, &policy).is_err());
    assert!(resolve_trace_input_paths("run\0.jsonl", None, &policy).is_err());
    assert!(resolve_trace_input_paths("missing.jsonl", None, &policy).is_err());
    assert!(verify_regular_trace_inputs(&root_canon, None, &policy).is_err());

    let ext_file = outside.join("escape.jsonl");
    fs::write(&ext_file, "{}\n").expect("write ext");
    let escape_link = root_canon.join("escape.jsonl");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&ext_file, &escape_link).expect("create symlink");
        assert!(resolve_trace_input_paths("escape.jsonl", None, &policy).is_err());
    }

    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&outside);
}
