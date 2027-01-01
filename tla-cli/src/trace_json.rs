use std::collections::BTreeSet;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use tla_seal::sha256_hex;

use crate::trace_json_types::parse_number_at;
pub use crate::trace_json_types::{
    ParsedTrace, TraceInputFormat, TraceJsonError, TraceJsonVal, TraceParseLimits, TraceRecord,
    MAX_ARRAY_ITEMS, MAX_EXPONENT_ABS, MAX_JSON_DEPTH, MAX_MAP_FILE_BYTES, MAX_NUMERIC_DIGITS,
    MAX_OBJECT_KEYS, MAX_STRING_BYTES, MAX_TOTAL_TRACE_BYTES, MAX_TRACE_LINE_BYTES,
    MAX_TRACE_RECORDS,
};

pub fn read_bounded_file(path: &Path, limit: usize) -> Result<Vec<u8>, TraceJsonError> {
    let mut file = File::open(path).map_err(|e| TraceJsonError::Io(e.to_string()))?;
    let mut buf = Vec::new();
    let mut limited = (&mut file).take((limit as u64).saturating_add(1));
    limited
        .read_to_end(&mut buf)
        .map_err(|e| TraceJsonError::Io(e.to_string()))?;
    if buf.len() > limit {
        return Err(TraceJsonError::Io(format!(
            "file exceeds maximum allowed size ({limit} bytes)"
        )));
    }
    Ok(buf)
}

pub fn parse_json_value(
    input: &str,
    line: usize,
    limits: TraceParseLimits,
) -> Result<TraceJsonVal, TraceJsonError> {
    let limits = limits.clamped();
    let mut parser = JsonParser::new(input.as_bytes(), line, limits);
    parser.skip_ws();
    let val = parser.parse_value(0)?;
    parser.skip_ws();
    if !parser.is_eof() {
        return Err(TraceJsonError::Syntax {
            line,
            msg: "trailing characters after JSON value".to_string(),
        });
    }
    Ok(val)
}

pub fn parse_trace_jsonl_file(
    path: &Path,
    limits: TraceParseLimits,
) -> Result<ParsedTrace, TraceJsonError> {
    let limits = limits.clamped();
    let bytes = read_bounded_file(path, limits.max_total_bytes)?;
    parse_trace_jsonl_bytes(&bytes, limits)
}

pub fn parse_trace_jsonl_bytes(
    bytes: &[u8],
    limits: TraceParseLimits,
) -> Result<ParsedTrace, TraceJsonError> {
    let limits = limits.clamped();
    if bytes.len() > limits.max_total_bytes {
        return Err(TraceJsonError::Io(format!(
            "trace exceeds maximum allowed size ({} bytes)",
            limits.max_total_bytes
        )));
    }
    let sha256 = sha256_hex(bytes);
    if let Ok(full_text) = std::str::from_utf8(bytes) {
        let trimmed = full_text.trim();
        if trimmed.starts_with('{') {
            if let Ok(val) = parse_json_value(trimmed, 1, limits) {
                if val.get("schema").and_then(TraceJsonVal::as_str) == Some("tlcrs.trace.v1") {
                    return extract_native_tlcrs_v1(val, limits, sha256);
                }
            }
        }
    }

    let mut records = Vec::new();
    for (idx, raw_line) in bytes.split(|&b| b == b'\n').enumerate() {
        let line_no = idx + 1;
        let line_bytes = raw_line.strip_suffix(b"\r").unwrap_or(raw_line);
        if line_bytes.len() > limits.max_line_bytes {
            return Err(TraceJsonError::LineTooLong {
                line: line_no,
                limit: limits.max_line_bytes,
            });
        }
        let text = std::str::from_utf8(line_bytes)
            .map_err(|_| TraceJsonError::InvalidUtf8 { line: line_no })?;
        let trimmed = text.trim();
        if trimmed.is_empty() {
            continue;
        }
        if records.len() >= limits.max_records {
            return Err(TraceJsonError::TooManyRecords {
                limit: limits.max_records,
            });
        }
        let val = parse_json_value(trimmed, line_no, limits)?;
        let TraceJsonVal::Obj(fields) = val else {
            return Err(TraceJsonError::ExpectedObject { line: line_no });
        };
        records.push(TraceRecord {
            line: line_no,
            fields,
        });
    }
    Ok(ParsedTrace {
        format: TraceInputFormat::Jsonl,
        records,
        sha256,
    })
}

fn extract_native_tlcrs_v1(
    val: TraceJsonVal,
    limits: TraceParseLimits,
    sha256: String,
) -> Result<ParsedTrace, TraceJsonError> {
    let TraceJsonVal::Obj(top) = val else {
        return Err(TraceJsonError::ExpectedObject { line: 1 });
    };
    let trace_val = top
        .iter()
        .find(|(k, _)| k == "steps")
        .or_else(|| top.iter().find(|(k, _)| k == "trace"))
        .map(|(_, v)| v.clone())
        .ok_or_else(|| TraceJsonError::Syntax {
            line: 1,
            msg: "tlcrs.trace.v1 document missing 'steps' or 'trace' array".to_string(),
        })?;
    let TraceJsonVal::Arr(steps) = trace_val else {
        return Err(TraceJsonError::Syntax {
            line: 1,
            msg: "tlcrs.trace.v1 'trace' field must be an array".to_string(),
        });
    };
    if steps.len() > limits.max_records {
        return Err(TraceJsonError::TooManyRecords {
            limit: limits.max_records,
        });
    }
    let mut records = Vec::with_capacity(steps.len());
    for (idx, step) in steps.into_iter().enumerate() {
        let TraceJsonVal::Obj(fields) = step else {
            return Err(TraceJsonError::ExpectedObject { line: idx + 1 });
        };
        records.push(TraceRecord {
            line: idx + 1,
            fields,
        });
    }
    Ok(ParsedTrace {
        format: TraceInputFormat::NativeTlcrsV1,
        records,
        sha256,
    })
}

struct JsonParser<'a> {
    src: &'a [u8],
    pos: usize,
    line: usize,
    limits: TraceParseLimits,
}

impl<'a> JsonParser<'a> {
    fn new(src: &'a [u8], line: usize, limits: TraceParseLimits) -> Self {
        Self {
            src,
            pos: 0,
            line,
            limits,
        }
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.src.len()
    }

    fn peek(&self) -> Option<u8> {
        self.src.get(self.pos).copied()
    }

    fn next_byte(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
    }

    fn skip_ws(&mut self) {
        while let Some(b) = self.peek() {
            if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn err(&self, msg: &str) -> TraceJsonError {
        TraceJsonError::Syntax {
            line: self.line,
            msg: msg.to_string(),
        }
    }

    fn parse_value(&mut self, depth: usize) -> Result<TraceJsonVal, TraceJsonError> {
        self.skip_ws();
        let Some(b) = self.peek() else {
            return Err(self.err("unexpected end of input"));
        };
        match b {
            b'{' => self.parse_object(depth + 1),
            b'[' => self.parse_array(depth + 1),
            b'"' => Ok(TraceJsonVal::Str(self.parse_string()?)),
            b't' => self.parse_literal(b"true", TraceJsonVal::Bool(true)),
            b'f' => self.parse_literal(b"false", TraceJsonVal::Bool(false)),
            b'n' => self.parse_literal(b"null", TraceJsonVal::Null),
            b'-' | b'0'..=b'9' => parse_number_at(self.src, &mut self.pos, self.line, self.limits),
            _ => Err(self.err("unexpected token")),
        }
    }

    fn parse_literal(
        &mut self,
        lit: &[u8],
        val: TraceJsonVal,
    ) -> Result<TraceJsonVal, TraceJsonError> {
        if self.src.get(self.pos..self.pos + lit.len()) == Some(lit) {
            self.pos += lit.len();
            Ok(val)
        } else {
            Err(self.err("invalid literal"))
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<TraceJsonVal, TraceJsonError> {
        if depth > self.limits.max_depth {
            return Err(TraceJsonError::DepthLimitExceeded {
                line: self.line,
                limit: self.limits.max_depth,
            });
        }
        self.pos += 1;
        self.skip_ws();
        let mut entries = Vec::new();
        let mut seen = BTreeSet::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(TraceJsonVal::Obj(entries));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(self.err("expected object key string"));
            }
            let key = self.parse_string()?;
            if !seen.insert(key.clone()) {
                return Err(TraceJsonError::DuplicateKey {
                    line: self.line,
                    key,
                });
            }
            if entries.len() >= self.limits.max_object_keys {
                return Err(TraceJsonError::ObjectKeyLimitExceeded {
                    line: self.line,
                    limit: self.limits.max_object_keys,
                });
            }
            self.skip_ws();
            if self.next_byte() != Some(b':') {
                return Err(self.err("expected ':' after object key"));
            }
            let val = self.parse_value(depth)?;
            entries.push((key, val));
            self.skip_ws();
            match self.next_byte() {
                Some(b',') => continue,
                Some(b'}') => return Ok(TraceJsonVal::Obj(entries)),
                _ => return Err(self.err("expected ',' or '}' in object")),
            }
        }
    }

    fn parse_array(&mut self, depth: usize) -> Result<TraceJsonVal, TraceJsonError> {
        if depth > self.limits.max_depth {
            return Err(TraceJsonError::DepthLimitExceeded {
                line: self.line,
                limit: self.limits.max_depth,
            });
        }
        self.pos += 1;
        self.skip_ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(TraceJsonVal::Arr(items));
        }
        loop {
            if items.len() >= self.limits.max_array_items {
                return Err(TraceJsonError::ArrayItemLimitExceeded {
                    line: self.line,
                    limit: self.limits.max_array_items,
                });
            }
            items.push(self.parse_value(depth)?);
            self.skip_ws();
            match self.next_byte() {
                Some(b',') => continue,
                Some(b']') => return Ok(TraceJsonVal::Arr(items)),
                _ => return Err(self.err("expected ',' or ']' in array")),
            }
        }
    }

    fn parse_string(&mut self) -> Result<String, TraceJsonError> {
        self.pos += 1;
        let mut out = String::new();
        loop {
            let Some(b) = self.next_byte() else {
                return Err(self.err("unterminated string"));
            };
            match b {
                b'"' => return Ok(out),
                b'\\' => self.parse_escape(&mut out)?,
                0x00..=0x1f => return Err(self.err("unescaped control character in string")),
                0x20..=0x7f => {
                    out.push(b as char);
                }
                _ => {
                    let start = self.pos - 1;
                    let tail = std::str::from_utf8(&self.src[start..])
                        .map_err(|_| TraceJsonError::InvalidUtf8 { line: self.line })?;
                    let ch = tail
                        .chars()
                        .next()
                        .ok_or_else(|| self.err("invalid UTF-8 character"))?;
                    self.pos = start + ch.len_utf8();
                    out.push(ch);
                }
            }
            if out.len() > self.limits.max_string_bytes {
                return Err(TraceJsonError::StringTooLong {
                    line: self.line,
                    limit: self.limits.max_string_bytes,
                });
            }
        }
    }

    fn parse_escape(&mut self, out: &mut String) -> Result<(), TraceJsonError> {
        let Some(esc) = self.next_byte() else {
            return Err(self.err("unterminated escape sequence"));
        };
        let ch = match esc {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{0008}',
            b'f' => '\u{000c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => self.parse_unicode_escape()?,
            _ => return Err(self.err("invalid escape sequence")),
        };
        out.push(ch);
        Ok(())
    }

    fn parse_unicode_escape(&mut self) -> Result<char, TraceJsonError> {
        let first = self.parse_hex4()?;
        if (0xD800..=0xDBFF).contains(&first) {
            if self.src.get(self.pos..self.pos + 2) != Some(b"\\u") {
                return Err(self.err("lone high surrogate"));
            }
            self.pos += 2;
            let second = self.parse_hex4()?;
            if !(0xDC00..=0xDFFF).contains(&second) {
                return Err(self.err("invalid low surrogate"));
            }
            let code = 0x10000 + (((first - 0xD800) as u32) << 10) + ((second - 0xDC00) as u32);
            return char::from_u32(code).ok_or_else(|| self.err("invalid surrogate pair"));
        }
        if (0xDC00..=0xDFFF).contains(&first) {
            return Err(self.err("lone low surrogate"));
        }
        char::from_u32(first as u32).ok_or_else(|| self.err("invalid unicode scalar"))
    }

    fn parse_hex4(&mut self) -> Result<u16, TraceJsonError> {
        let slice = self
            .src
            .get(self.pos..self.pos + 4)
            .ok_or_else(|| self.err("short unicode escape"))?;
        self.pos += 4;
        let text = std::str::from_utf8(slice).map_err(|_| self.err("bad unicode escape"))?;
        u16::from_str_radix(text, 16).map_err(|_| self.err("bad hex digit in unicode escape"))
    }
}

pub fn io_err_to_trace(err: io::Error) -> TraceJsonError {
    TraceJsonError::Io(err.to_string())
}
