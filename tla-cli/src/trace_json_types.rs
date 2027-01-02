use std::fmt;

pub const MAX_TRACE_LINE_BYTES: usize = 256 * 1024;
pub const MAX_TRACE_RECORDS: usize = 50_000;
pub const MAX_JSON_DEPTH: usize = 32;
pub const MAX_OBJECT_KEYS: usize = 1024;
pub const MAX_ARRAY_ITEMS: usize = 4096;
pub const MAX_STRING_BYTES: usize = 64 * 1024;
pub const MAX_MAP_FILE_BYTES: usize = 1024 * 1024;
pub const MAX_TOTAL_TRACE_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_NUMERIC_DIGITS: usize = 128;
pub const MAX_EXPONENT_ABS: i32 = 38;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraceParseLimits {
    pub max_line_bytes: usize,
    pub max_records: usize,
    pub max_depth: usize,
    pub max_object_keys: usize,
    pub max_array_items: usize,
    pub max_string_bytes: usize,
    pub max_map_bytes: usize,
    pub max_total_bytes: usize,
    pub max_numeric_digits: usize,
    pub max_exponent_abs: i32,
}

impl Default for TraceParseLimits {
    fn default() -> Self {
        Self {
            max_line_bytes: MAX_TRACE_LINE_BYTES,
            max_records: MAX_TRACE_RECORDS,
            max_depth: MAX_JSON_DEPTH,
            max_object_keys: MAX_OBJECT_KEYS,
            max_array_items: MAX_ARRAY_ITEMS,
            max_string_bytes: MAX_STRING_BYTES,
            max_map_bytes: MAX_MAP_FILE_BYTES,
            max_total_bytes: MAX_TOTAL_TRACE_BYTES,
            max_numeric_digits: MAX_NUMERIC_DIGITS,
            max_exponent_abs: MAX_EXPONENT_ABS,
        }
    }
}

impl TraceParseLimits {
    pub fn clamped(self) -> Self {
        Self {
            max_line_bytes: self.max_line_bytes.min(MAX_TRACE_LINE_BYTES),
            max_records: self.max_records.min(MAX_TRACE_RECORDS),
            max_depth: self.max_depth.min(MAX_JSON_DEPTH),
            max_object_keys: self.max_object_keys.min(MAX_OBJECT_KEYS),
            max_array_items: self.max_array_items.min(MAX_ARRAY_ITEMS),
            max_string_bytes: self.max_string_bytes.min(MAX_STRING_BYTES),
            max_map_bytes: self.max_map_bytes.min(MAX_MAP_FILE_BYTES),
            max_total_bytes: self.max_total_bytes.min(MAX_TOTAL_TRACE_BYTES),
            max_numeric_digits: self.max_numeric_digits.min(MAX_NUMERIC_DIGITS),
            max_exponent_abs: self.max_exponent_abs.clamp(0, MAX_EXPONENT_ABS),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraceJsonVal {
    Null,
    Bool(bool),
    Int(i128),
    Rational { num: i128, den: i128 },
    Str(String),
    Arr(Vec<TraceJsonVal>),
    Obj(Vec<(String, TraceJsonVal)>),
}

impl TraceJsonVal {
    pub fn as_obj(&self) -> Option<&[(String, TraceJsonVal)]> {
        match self {
            Self::Obj(entries) => Some(entries.as_slice()),
            _ => None,
        }
    }

    pub fn as_arr(&self) -> Option<&[TraceJsonVal]> {
        match self {
            Self::Arr(items) => Some(items.as_slice()),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_i128(&self) -> Option<i128> {
        match self {
            Self::Int(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn get(&self, key: &str) -> Option<&TraceJsonVal> {
        self.as_obj()?
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraceJsonError {
    Io(String),
    InvalidUtf8 { line: usize },
    LineTooLong { line: usize, limit: usize },
    TooManyRecords { limit: usize },
    DepthLimitExceeded { line: usize, limit: usize },
    ObjectKeyLimitExceeded { line: usize, limit: usize },
    ArrayItemLimitExceeded { line: usize, limit: usize },
    StringTooLong { line: usize, limit: usize },
    DuplicateKey { line: usize, key: String },
    IntegerOutOfRange { line: usize, raw: String },
    NumericOutOfRange { line: usize, raw: String },
    Syntax { line: usize, msg: String },
    ExpectedObject { line: usize },
    MapTooLarge { limit: usize },
    UnknownMapKey { key: String },
    InvalidMapField { field: String, msg: String },
}

impl fmt::Display for TraceJsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(msg) => write!(f, "trace I/O error: {msg}"),
            Self::InvalidUtf8 { line } => write!(f, "line {line}: invalid UTF-8"),
            Self::LineTooLong { line, limit } => {
                write!(f, "line {line}: exceeds byte limit {limit}")
            }
            Self::TooManyRecords { limit } => {
                write!(f, "trace exceeds record limit {limit}")
            }
            Self::DepthLimitExceeded { line, limit } => {
                write!(f, "line {line}: JSON nesting exceeds depth limit {limit}")
            }
            Self::ObjectKeyLimitExceeded { line, limit } => {
                write!(f, "line {line}: object exceeds key limit {limit}")
            }
            Self::ArrayItemLimitExceeded { line, limit } => {
                write!(f, "line {line}: array exceeds item limit {limit}")
            }
            Self::StringTooLong { line, limit } => {
                write!(f, "line {line}: string exceeds byte limit {limit}")
            }
            Self::DuplicateKey { line, key } => {
                write!(f, "line {line}: duplicate JSON key '{key}'")
            }
            Self::IntegerOutOfRange { line, raw } => {
                write!(f, "line {line}: integer out of i128 range: {raw}")
            }
            Self::NumericOutOfRange { line, raw } => {
                write!(f, "line {line}: numeric value out of range: {raw}")
            }
            Self::Syntax { line, msg } => write!(f, "line {line}: JSON syntax error: {msg}"),
            Self::ExpectedObject { line } => write!(f, "line {line}: expected JSON object"),
            Self::MapTooLarge { limit } => write!(f, "trace map exceeds byte limit {limit}"),
            Self::UnknownMapKey { key } => write!(f, "trace map contains unknown key '{key}'"),
            Self::InvalidMapField { field, msg } => {
                write!(f, "trace map field '{field}' is invalid: {msg}")
            }
        }
    }
}

impl std::error::Error for TraceJsonError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraceInputFormat {
    Jsonl,
    NativeTlcrsV1,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceRecord {
    pub line: usize,
    pub fields: Vec<(String, TraceJsonVal)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedTrace {
    pub format: TraceInputFormat,
    pub records: Vec<TraceRecord>,
    pub sha256: String,
}

pub(crate) fn parse_number_at(
    src: &[u8],
    pos: &mut usize,
    line: usize,
    limits: TraceParseLimits,
) -> Result<TraceJsonVal, TraceJsonError> {
    let start = *pos;
    let syntax = |msg: &str| TraceJsonError::Syntax {
        line,
        msg: msg.to_string(),
    };
    let neg = if src.get(*pos) == Some(&b'-') {
        *pos += 1;
        true
    } else {
        false
    };
    let int_start = *pos;
    match src.get(*pos) {
        Some(b'0') => *pos += 1,
        Some(b'1'..=b'9') => {
            *pos += 1;
            while matches!(src.get(*pos), Some(b'0'..=b'9')) {
                *pos += 1;
            }
        }
        _ => return Err(syntax("invalid number")),
    }
    let int_end = *pos;
    let mut frac_slice: &[u8] = &[];
    let has_dot = if src.get(*pos) == Some(&b'.') {
        *pos += 1;
        let fs = *pos;
        while matches!(src.get(*pos), Some(b'0'..=b'9')) {
            *pos += 1;
        }
        if *pos == fs {
            return Err(syntax("missing fractional digits"));
        }
        frac_slice = &src[fs..*pos];
        true
    } else {
        false
    };
    let mut exp_val: i32 = 0;
    let has_exp = if matches!(src.get(*pos), Some(b'e' | b'E')) {
        *pos += 1;
        let exp_neg = match src.get(*pos) {
            Some(b'-') => {
                *pos += 1;
                true
            }
            Some(b'+') => {
                *pos += 1;
                false
            }
            _ => false,
        };
        let es = *pos;
        while matches!(src.get(*pos), Some(b'0'..=b'9')) {
            *pos += 1;
        }
        if *pos == es {
            return Err(syntax("missing exponent digits"));
        }
        let raw_exp =
            std::str::from_utf8(&src[es..*pos]).map_err(|_| syntax("invalid exponent"))?;
        let parsed = raw_exp
            .parse::<i32>()
            .map_err(|_| TraceJsonError::NumericOutOfRange {
                line,
                raw: String::from_utf8_lossy(&src[start..*pos]).into_owned(),
            })?;
        exp_val = if exp_neg { -parsed } else { parsed };
        true
    } else {
        false
    };
    let raw = String::from_utf8_lossy(&src[start..*pos]).into_owned();
    let digit_count = (int_end - int_start) + frac_slice.len();
    if digit_count > limits.max_numeric_digits {
        return Err(TraceJsonError::NumericOutOfRange { line, raw });
    }
    if !has_dot && !has_exp {
        let val = raw
            .parse::<i128>()
            .map_err(|_| TraceJsonError::IntegerOutOfRange { line, raw })?;
        return Ok(TraceJsonVal::Int(val));
    }
    if exp_val.abs() > limits.max_exponent_abs {
        return Err(TraceJsonError::NumericOutOfRange { line, raw });
    }
    let frac_len =
        i32::try_from(frac_slice.len()).map_err(|_| TraceJsonError::NumericOutOfRange {
            line,
            raw: raw.clone(),
        })?;
    let scale = exp_val
        .checked_sub(frac_len)
        .ok_or_else(|| TraceJsonError::NumericOutOfRange {
            line,
            raw: raw.clone(),
        })?;
    if scale.abs() > limits.max_exponent_abs {
        return Err(TraceJsonError::NumericOutOfRange { line, raw });
    }
    let mut mantissa: u128 = 0;
    for &d in src[int_start..int_end].iter().chain(frac_slice.iter()) {
        mantissa = mantissa
            .checked_mul(10)
            .and_then(|v| v.checked_add((d - b'0') as u128))
            .ok_or_else(|| TraceJsonError::NumericOutOfRange {
                line,
                raw: raw.clone(),
            })?;
    }
    let (num_u, den_u) = if scale >= 0 {
        let factor =
            10u128
                .checked_pow(scale as u32)
                .ok_or_else(|| TraceJsonError::NumericOutOfRange {
                    line,
                    raw: raw.clone(),
                })?;
        let n = mantissa
            .checked_mul(factor)
            .ok_or_else(|| TraceJsonError::NumericOutOfRange {
                line,
                raw: raw.clone(),
            })?;
        (n, 1u128)
    } else {
        let d = 10u128.checked_pow((-scale) as u32).ok_or_else(|| {
            TraceJsonError::NumericOutOfRange {
                line,
                raw: raw.clone(),
            }
        })?;
        (mantissa, d)
    };
    let g = gcd_u128(num_u, den_u);
    let num =
        signed_from_u128(num_u / g, neg).ok_or_else(|| TraceJsonError::NumericOutOfRange {
            line,
            raw: raw.clone(),
        })?;
    let den =
        i128::try_from(den_u / g).map_err(|_| TraceJsonError::NumericOutOfRange { line, raw })?;
    if den == 1 {
        Ok(TraceJsonVal::Int(num))
    } else {
        Ok(TraceJsonVal::Rational { num, den })
    }
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn signed_from_u128(mag: u128, neg: bool) -> Option<i128> {
    if neg {
        if mag == 0 {
            Some(0)
        } else if mag <= i128::MAX as u128 {
            Some(-(mag as i128))
        } else if mag == (i128::MAX as u128) + 1 {
            Some(i128::MIN)
        } else {
            None
        }
    } else {
        i128::try_from(mag).ok()
    }
}
