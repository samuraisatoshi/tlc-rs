use std::io::{self, BufRead, Read, Write};

use crate::llm::json::json_escape;

pub const MAX_RPC_BYTES: usize = 4 * 1024 * 1024;
const MAX_HEADER_LINE: usize = 1024;
const MAX_HEADERS: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Framing {
    Line,
    ContentLength,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JVal {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<JVal>),
    Obj(Vec<(String, JVal)>),
}

impl JVal {
    pub fn get(&self, key: &str) -> Option<&JVal> {
        match self {
            JVal::Obj(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn is_object(&self) -> bool {
        matches!(self, JVal::Obj(_))
    }

    pub fn is_valid_id(&self) -> bool {
        matches!(self, JVal::Null | JVal::Num(_) | JVal::Str(_))
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            JVal::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            JVal::Bool(b) => Some(*b),
            JVal::Str(s) if s == "true" || s == "1" => Some(true),
            JVal::Str(s) if s == "false" || s == "0" => Some(false),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            JVal::Num(raw) => raw.parse::<i64>().ok(),
            _ => None,
        }
    }

    pub fn to_id_json(&self) -> String {
        match self {
            JVal::Num(raw) => raw.clone(),
            JVal::Str(s) => format!("\"{}\"", json_escape(s)),
            _ => "null".to_string(),
        }
    }
}

pub fn read_message(
    reader: &mut dyn BufRead,
    framing_hint: &mut Framing,
) -> io::Result<Option<(String, Framing)>> {
    loop {
        let Some(line) = read_bounded_line(reader, MAX_RPC_BYTES)? else {
            return Ok(None);
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some((first_name, first_val)) = split_mime_header(trimmed) {
            *framing_hint = Framing::ContentLength;
            if line.len() > MAX_HEADER_LINE {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "MIME header line exceeds maximum length",
                ));
            }
            let mut content_len: Option<usize> = None;
            if first_name.eq_ignore_ascii_case("content-length") {
                content_len = Some(parse_content_len(first_val)?);
            }
            let mut header_count = 1usize;
            loop {
                let Some(hdr) = read_bounded_line(reader, MAX_HEADER_LINE)? else {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "unexpected EOF inside MIME header block",
                    ));
                };
                let htrim = hdr.trim();
                if htrim.is_empty() {
                    break;
                }
                header_count += 1;
                if header_count > MAX_HEADERS {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "too many MIME headers",
                    ));
                }
                let Some((hname, hval)) = split_mime_header(htrim) else {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "malformed MIME header",
                    ));
                };
                if hname.eq_ignore_ascii_case("content-length") {
                    if content_len.is_some() {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "duplicate Content-Length header",
                        ));
                    }
                    content_len = Some(parse_content_len(hval)?);
                }
            }
            let Some(len) = content_len else {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "missing Content-Length header",
                ));
            };
            let mut buf = vec![0u8; len];
            reader.read_exact(&mut buf)?;
            let body = String::from_utf8(buf)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            return Ok(Some((body, Framing::ContentLength)));
        }
        *framing_hint = Framing::Line;
        return Ok(Some((trimmed.to_string(), Framing::Line)));
    }
}

fn read_bounded_line(reader: &mut dyn BufRead, limit: usize) -> io::Result<Option<String>> {
    let mut buf = Vec::new();
    let mut limited = (&mut *reader).take((limit + 1) as u64);
    let n = limited.read_until(b'\n', &mut buf)?;
    if n == 0 {
        return Ok(None);
    }
    if buf.len() > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "JSON-RPC message exceeds maximum size",
        ));
    }
    String::from_utf8(buf)
        .map(Some)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

fn split_mime_header(trimmed: &str) -> Option<(&str, &str)> {
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        return None;
    }
    let (name, val) = trimmed.split_once(':')?;
    if !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        Some((name, val.trim()))
    } else {
        None
    }
}

fn parse_content_len(raw: &str) -> io::Result<usize> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid Content-Length",
        ));
    }
    let len: usize = trimmed
        .parse()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid Content-Length"))?;
    if len > MAX_RPC_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Content-Length exceeds maximum size",
        ));
    }
    Ok(len)
}

pub fn write_message(writer: &mut dyn Write, framing: Framing, payload: &str) -> io::Result<()> {
    match framing {
        Framing::Line => {
            writer.write_all(payload.as_bytes())?;
            writer.write_all(b"\n")?;
        }
        Framing::ContentLength => {
            write!(
                writer,
                "Content-Length: {}\r\n\r\n{}",
                payload.len(),
                payload
            )?;
        }
    }
    writer.flush()
}

pub fn rpc_ok(id_json: &str, result_json: &str) -> String {
    format!("{{\"jsonrpc\":\"2.0\",\"id\":{id_json},\"result\":{result_json}}}")
}

pub fn rpc_err(id_json: &str, code: i32, message: &str) -> String {
    format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":{id_json},\"error\":{{\"code\":{code},\"message\":\"{}\"}}}}",
        json_escape(message)
    )
}

pub fn parse_json(src: &str) -> Result<JVal, String> {
    let mut parser = Parser {
        src,
        bytes: src.as_bytes(),
        pos: 0,
    };
    let val = parser.parse_value(0)?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err("trailing characters after JSON value".to_string());
    }
    Ok(val)
}

struct Parser<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b' ' | b'\t' | b'\r' | b'\n')
        {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_value(&mut self, depth: usize) -> Result<JVal, String> {
        if depth > 64 {
            return Err("JSON nesting depth exceeded".to_string());
        }
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_object(depth + 1),
            Some(b'[') => self.parse_array(depth + 1),
            Some(b'"') => self.parse_string().map(JVal::Str),
            Some(b't') => self.consume_lit(b"true", JVal::Bool(true)),
            Some(b'f') => self.consume_lit(b"false", JVal::Bool(false)),
            Some(b'n') => self.consume_lit(b"null", JVal::Null),
            Some(c) if c == b'-' || c.is_ascii_digit() => self.parse_number(),
            _ => Err("unexpected token in JSON".to_string()),
        }
    }

    fn consume_lit(&mut self, lit: &[u8], out: JVal) -> Result<JVal, String> {
        if self.bytes[self.pos..].starts_with(lit) {
            self.pos += lit.len();
            Ok(out)
        } else {
            Err("invalid JSON literal".to_string())
        }
    }

    fn parse_number(&mut self) -> Result<JVal, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => {
                self.pos += 1;
                if self.peek().is_some_and(|c| c.is_ascii_digit()) {
                    return Err("leading zero in JSON number".to_string());
                }
            }
            Some(b'1'..=b'9') => {
                self.pos += 1;
                while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                    self.pos += 1;
                }
            }
            _ => return Err("invalid JSON number".to_string()),
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            if !self.peek().is_some_and(|c| c.is_ascii_digit()) {
                return Err("expected digit after decimal point".to_string());
            }
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !self.peek().is_some_and(|c| c.is_ascii_digit()) {
                return Err("expected digit in exponent".to_string());
            }
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        Ok(JVal::Num(self.src[start..self.pos].to_string()))
    }

    fn parse_string(&mut self) -> Result<String, String> {
        if self.peek() != Some(b'"') {
            return Err("expected '\"'".to_string());
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            if b == b'"' {
                return Ok(out);
            }
            if b < 0x20 {
                return Err("unescaped control character in JSON string".to_string());
            }
            if b == b'\\' {
                let esc = *self.bytes.get(self.pos).ok_or("unterminated escape")?;
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000C}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let u1 = self.read_hex4()?;
                        if (0xD800..=0xDBFF).contains(&u1) {
                            if !self.bytes[self.pos..].starts_with(b"\\u") {
                                return Err("unpaired UTF-16 high surrogate".to_string());
                            }
                            self.pos += 2;
                            let u2 = self.read_hex4()?;
                            if !(0xDC00..=0xDFFF).contains(&u2) {
                                return Err("invalid UTF-16 low surrogate".to_string());
                            }
                            let combined =
                                0x10000 + (((u1 as u32 - 0xD800) << 10) | (u2 as u32 - 0xDC00));
                            let ch = char::from_u32(combined).ok_or("invalid unicode scalar")?;
                            out.push(ch);
                        } else if (0xDC00..=0xDFFF).contains(&u1) {
                            return Err("unpaired UTF-16 low surrogate".to_string());
                        } else {
                            let ch = char::from_u32(u1 as u32).ok_or("invalid unicode scalar")?;
                            out.push(ch);
                        }
                    }
                    _ => return Err("invalid escape sequence".to_string()),
                }
                continue;
            }
            if b < 0x80 {
                out.push(b as char);
                continue;
            }
            self.pos -= 1;
            let ch = self.src[self.pos..].chars().next().ok_or("empty utf8")?;
            out.push(ch);
            self.pos += ch.len_utf8();
        }
        Err("unterminated JSON string".to_string())
    }

    fn read_hex4(&mut self) -> Result<u16, String> {
        if self.pos + 4 > self.bytes.len() {
            return Err("short \\u escape".to_string());
        }
        let slice = &self.bytes[self.pos..self.pos + 4];
        if !slice.iter().all(u8::is_ascii_hexdigit) {
            return Err("invalid hex digits".to_string());
        }
        let hex = std::str::from_utf8(slice).map_err(|_| "invalid hex utf8")?;
        self.pos += 4;
        u16::from_str_radix(hex, 16).map_err(|_| "invalid hex digits".to_string())
    }

    fn parse_array(&mut self, depth: usize) -> Result<JVal, String> {
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JVal::Arr(items));
        }
        loop {
            items.push(self.parse_value(depth)?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(JVal::Arr(items));
                }
                _ => return Err("expected ',' or ']' in array".to_string()),
            }
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<JVal, String> {
        self.pos += 1;
        let mut entries = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JVal::Obj(entries));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err("expected ':' in object".to_string());
            }
            self.pos += 1;
            let val = self.parse_value(depth)?;
            entries.push((key, val));
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(JVal::Obj(entries));
                }
                _ => return Err("expected ',' or '}' in object".to_string()),
            }
        }
    }
}
