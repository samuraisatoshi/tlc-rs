use std::collections::BTreeMap;
use std::path::Path;

use tla_seal::sha256_hex;

use crate::trace_json::{
    parse_json_value, read_bounded_file, TraceJsonError, TraceJsonVal, TraceParseLimits,
};

pub const TRACE_MAP_SCHEMA: &str = "tlcrs.trace_map.v1";
pub const MAX_SILENT_DEPTH_CAP: usize = 4;
pub const MAX_FRONTIER_CAP: usize = 10_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceMapSpec {
    pub schema: String,
    pub action_field: Option<String>,
    pub seq_field: Option<String>,
    pub variables: BTreeMap<String, String>,
    pub actions: BTreeMap<String, String>,
    pub dropped_fields: Vec<String>,
    pub domain_concepts: BTreeMap<String, String>,
    pub max_silent_depth: Option<usize>,
    pub max_frontier: Option<usize>,
    pub sha256: String,
}

impl TraceMapSpec {
    pub fn empty() -> Self {
        Self {
            schema: TRACE_MAP_SCHEMA.to_string(),
            action_field: None,
            seq_field: None,
            variables: BTreeMap::new(),
            actions: BTreeMap::new(),
            dropped_fields: Vec::new(),
            domain_concepts: BTreeMap::new(),
            max_silent_depth: None,
            max_frontier: None,
            sha256: String::new(),
        }
    }
}

pub fn parse_trace_map_file(
    path: &Path,
    limits: TraceParseLimits,
) -> Result<TraceMapSpec, TraceJsonError> {
    let limits = limits.clamped();
    let bytes = read_bounded_file(path, limits.max_map_bytes).map_err(|err| match err {
        TraceJsonError::Io(msg) if msg.contains("maximum allowed size") => {
            TraceJsonError::MapTooLarge {
                limit: limits.max_map_bytes,
            }
        }
        other => other,
    })?;
    parse_trace_map_bytes(&bytes, limits)
}

pub fn parse_trace_map_bytes(
    bytes: &[u8],
    limits: TraceParseLimits,
) -> Result<TraceMapSpec, TraceJsonError> {
    let limits = limits.clamped();
    if bytes.len() > limits.max_map_bytes {
        return Err(TraceJsonError::MapTooLarge {
            limit: limits.max_map_bytes,
        });
    }
    let sha256 = sha256_hex(bytes);
    let text = std::str::from_utf8(bytes).map_err(|_| TraceJsonError::InvalidUtf8 { line: 1 })?;
    let val = parse_json_value(text, 1, limits)?;
    let TraceJsonVal::Obj(entries) = val else {
        return Err(TraceJsonError::ExpectedObject { line: 1 });
    };

    let mut spec = TraceMapSpec::empty();
    spec.sha256 = sha256;

    for (key, value) in entries {
        match key.as_str() {
            "schema" => {
                let s = expect_string(&key, &value)?;
                if s != TRACE_MAP_SCHEMA {
                    return Err(TraceJsonError::InvalidMapField {
                        field: key,
                        msg: format!("expected '{TRACE_MAP_SCHEMA}', got '{s}'"),
                    });
                }
                spec.schema = s;
            }
            "action_field" => {
                spec.action_field = Some(expect_string(&key, &value)?);
            }
            "seq_field" => {
                spec.seq_field = Some(expect_string(&key, &value)?);
            }
            "variables" => {
                spec.variables = expect_string_map(&key, value)?;
            }
            "actions" => {
                spec.actions = expect_string_map(&key, value)?;
            }
            "dropped_fields" => {
                spec.dropped_fields = expect_string_vec(&key, value)?;
            }
            "domain_concepts" => {
                spec.domain_concepts = expect_string_map(&key, value)?;
            }
            "max_silent_depth" => {
                let n = expect_usize(&key, &value)?;
                if n > MAX_SILENT_DEPTH_CAP {
                    return Err(TraceJsonError::InvalidMapField {
                        field: key,
                        msg: format!("must be <= {MAX_SILENT_DEPTH_CAP}"),
                    });
                }
                spec.max_silent_depth = Some(n);
            }
            "max_frontier" => {
                let n = expect_usize(&key, &value)?;
                if n == 0 || n > MAX_FRONTIER_CAP {
                    return Err(TraceJsonError::InvalidMapField {
                        field: key,
                        msg: format!("must be between 1 and {MAX_FRONTIER_CAP}"),
                    });
                }
                spec.max_frontier = Some(n);
            }
            _ => {
                return Err(TraceJsonError::UnknownMapKey { key });
            }
        }
    }

    Ok(spec)
}

fn expect_string(field: &str, value: &TraceJsonVal) -> Result<String, TraceJsonError> {
    value
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| TraceJsonError::InvalidMapField {
            field: field.to_string(),
            msg: "expected string".to_string(),
        })
}

fn expect_usize(field: &str, value: &TraceJsonVal) -> Result<usize, TraceJsonError> {
    let raw = value
        .as_i128()
        .ok_or_else(|| TraceJsonError::InvalidMapField {
            field: field.to_string(),
            msg: "expected non-negative integer".to_string(),
        })?;
    usize::try_from(raw).map_err(|_| TraceJsonError::InvalidMapField {
        field: field.to_string(),
        msg: "integer out of usize range".to_string(),
    })
}

fn expect_string_map(
    field: &str,
    value: TraceJsonVal,
) -> Result<BTreeMap<String, String>, TraceJsonError> {
    let TraceJsonVal::Obj(entries) = value else {
        return Err(TraceJsonError::InvalidMapField {
            field: field.to_string(),
            msg: "expected object mapping strings to strings".to_string(),
        });
    };
    let mut out = BTreeMap::new();
    for (k, v) in entries {
        let s = expect_string(field, &v)?;
        out.insert(k, s);
    }
    Ok(out)
}

fn expect_string_vec(field: &str, value: TraceJsonVal) -> Result<Vec<String>, TraceJsonError> {
    let TraceJsonVal::Arr(items) = value else {
        return Err(TraceJsonError::InvalidMapField {
            field: field.to_string(),
            msg: "expected array of strings".to_string(),
        });
    };
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        out.push(expect_string(field, &item)?);
    }
    Ok(out)
}
