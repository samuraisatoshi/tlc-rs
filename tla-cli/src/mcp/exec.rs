use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::history::home::Home;
use crate::history::id::{is_hash, is_run_id};
use crate::limits::{parse_duration, parse_size};
use crate::mcp::jsonrpc::JVal;

const MAX_CAPTURE_BYTES: usize = 2 * 1024 * 1024;
const MAX_SYNC_SECONDS: u64 = 300;
const MAX_ASYNC_SECONDS: u64 = 86_400;
const MAX_WORKERS: i64 = 64;
const MAX_ASYNC_RUNS: usize = 8;

static MCP_TMP_SEQ: AtomicU64 = AtomicU64::new(0);
static ACTIVE_ASYNC: AtomicUsize = AtomicUsize::new(0);
static FALLBACK_HOME: OnceLock<PathBuf> = OnceLock::new();

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolError {
    InvalidParams(String),
    Internal(String),
}

pub struct AsyncSlot;

impl AsyncSlot {
    pub fn acquire() -> Result<Self, ToolError> {
        loop {
            let cur = ACTIVE_ASYNC.load(Ordering::Relaxed);
            if cur >= MAX_ASYNC_RUNS {
                return Err(ToolError::InvalidParams(format!(
                    "too many concurrent async runs (max {MAX_ASYNC_RUNS}); pause or stop an active run first"
                )));
            }
            if ACTIVE_ASYNC
                .compare_exchange(cur, cur + 1, Ordering::AcqRel, Ordering::Relaxed)
                .is_ok()
            {
                return Ok(Self);
            }
        }
    }
}

impl Drop for AsyncSlot {
    fn drop(&mut self) {
        ACTIVE_ASYNC.fetch_sub(1, Ordering::AcqRel);
    }
}

pub fn self_exe() -> Result<PathBuf, ToolError> {
    std::env::current_exe()
        .map_err(|e| ToolError::Internal(format!("cannot resolve tlc-rs binary: {e}")))
}

pub fn resolve_checked_path(raw: &str, field: &str) -> Result<PathBuf, ToolError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err(ToolError::InvalidParams(format!(
            "invalid empty or NUL path in '{field}'"
        )));
    }
    if trimmed.starts_with('-') {
        return Err(ToolError::InvalidParams(format!(
            "argument '{field}' must not start with '-'"
        )));
    }
    let path = Path::new(trimmed);
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        let cwd = std::env::current_dir()
            .map_err(|e| ToolError::Internal(format!("cannot resolve current directory: {e}")))?;
        cwd.join(path)
    };
    for comp in abs.components() {
        if let std::path::Component::Normal(seg) = comp {
            if seg.to_string_lossy().starts_with('-') {
                return Err(ToolError::InvalidParams(format!(
                    "path component in '{field}' must not start with '-'"
                )));
            }
        }
    }
    Ok(abs)
}

pub fn resolve_mcp_home(explicit: Option<&str>) -> Result<PathBuf, ToolError> {
    if let Some(raw) = explicit {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.contains('\0') || trimmed.starts_with('-') {
            return Err(ToolError::InvalidParams(
                "argument 'home' must be a valid absolute path".to_string(),
            ));
        }
        let home = Home::resolve(Some(trimmed), &|k| std::env::var(k).ok())
            .map_err(ToolError::InvalidParams)?;
        home.create().map_err(ToolError::Internal)?;
        return Ok(home.root().to_path_buf());
    }
    if let Ok(home) = Home::resolve(None, &|k| std::env::var(k).ok()) {
        home.create().map_err(ToolError::Internal)?;
        return Ok(home.root().to_path_buf());
    }
    let root = match FALLBACK_HOME.get() {
        Some(existing) => existing.clone(),
        None => {
            let created = make_tmp_dir("home")?;
            let _ = FALLBACK_HOME.set(created.clone());
            FALLBACK_HOME.get().cloned().unwrap_or(created)
        }
    };
    let home =
        Home::resolve(Some(&root.display().to_string()), &|_| None).map_err(ToolError::Internal)?;
    home.create().map_err(ToolError::Internal)?;
    Ok(root)
}

pub fn validate_run_id(raw: &str) -> Result<&str, ToolError> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('-')
        || trimmed.starts_with('.')
        || trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains('\0')
        || !trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(ToolError::InvalidParams(format!(
            "invalid run_id '{trimmed}'"
        )));
    }
    Ok(trimmed)
}

pub fn parse_workers(args: &JVal) -> Result<i64, ToolError> {
    let Some(val) = args.get("workers") else {
        return Ok(1);
    };
    if matches!(val, JVal::Null) {
        return Ok(1);
    }
    let w = val.as_i64().ok_or_else(|| {
        ToolError::InvalidParams("workers must be an integer between 1 and 64".to_string())
    })?;
    if !(1..=MAX_WORKERS).contains(&w) {
        return Err(ToolError::InvalidParams(format!(
            "workers must be between 1 and {MAX_WORKERS} (got {w})"
        )));
    }
    Ok(w)
}

pub fn parse_max_time(args: &JVal, async_run: bool) -> Result<&str, ToolError> {
    let raw = args
        .get("max_time")
        .and_then(JVal::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("60s");
    if raw.starts_with('-') {
        return Err(ToolError::InvalidParams(
            "max_time must not start with '-'".to_string(),
        ));
    }
    let secs = parse_duration(raw).ok_or_else(|| {
        ToolError::InvalidParams(format!(
            "invalid max_time '{raw}' (expected e.g. 30s, 2m, 1h)"
        ))
    })?;
    let cap = if async_run {
        MAX_ASYNC_SECONDS
    } else {
        MAX_SYNC_SECONDS
    };
    if secs > cap {
        return Err(ToolError::InvalidParams(format!(
            "max_time '{raw}' exceeds maximum allowed ({cap}s) for this execution mode"
        )));
    }
    Ok(raw)
}

pub fn parse_max_memory(raw: &str) -> Result<&str, ToolError> {
    let trimmed = raw.trim();
    if trimmed.starts_with('-') || parse_size(trimmed).is_none() {
        return Err(ToolError::InvalidParams(format!(
            "invalid max_memory '{trimmed}' (expected e.g. 512MiB, 2GiB)"
        )));
    }
    Ok(trimmed)
}

pub fn exec_sync(args: &[String], cwd: Option<&Path>) -> Result<(i32, String, String), ToolError> {
    let exe = self_exe()?;
    let mut cmd = Command::new(exe);
    if let Some(dir) = cwd {
        if dir.is_dir() {
            cmd.current_dir(dir);
        }
    }
    let mut child = cmd
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| ToolError::Internal(format!("failed to spawn tlc-rs: {e}")))?;

    let mut out_pipe = child
        .stdout
        .take()
        .ok_or_else(|| ToolError::Internal("missing child stdout".to_string()))?;
    let mut err_pipe = child
        .stderr
        .take()
        .ok_or_else(|| ToolError::Internal("missing child stderr".to_string()))?;

    let out_handle = thread::spawn(move || read_capped(&mut out_pipe, MAX_CAPTURE_BYTES));
    let err_handle = thread::spawn(move || read_capped(&mut err_pipe, MAX_CAPTURE_BYTES));

    let status = child
        .wait()
        .map_err(|e| ToolError::Internal(format!("failed waiting on tlc-rs: {e}")))?;
    let stdout_bytes = out_handle.join().unwrap_or_default();
    let stderr_bytes = err_handle.join().unwrap_or_default();
    let code = status.code().unwrap_or(255);
    let stdout = String::from_utf8_lossy(&stdout_bytes).into_owned();
    let stderr = String::from_utf8_lossy(&stderr_bytes).into_owned();
    Ok((code, stdout, stderr))
}

fn read_capped(pipe: &mut dyn Read, max_bytes: usize) -> Vec<u8> {
    let mut buf = Vec::new();
    let _ = pipe.take(max_bytes as u64).read_to_end(&mut buf);
    let mut sink = [0u8; 4096];
    while let Ok(n) = pipe.read(&mut sink) {
        if n == 0 {
            break;
        }
    }
    buf
}

pub fn make_tmp_dir(prefix: &str) -> Result<PathBuf, ToolError> {
    let base = std::env::temp_dir();
    let pid = std::process::id();
    for attempt in 0..32u32 {
        let seq = MCP_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let nonce = random_u64() ^ ((attempt as u64) << 32);
        let dir = base.join(format!("tlcrs-mcp-{prefix}-{pid}-{seq}-{nonce:016x}"));
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        if builder.create(&dir).is_ok() {
            return Ok(dir);
        }
    }
    Err(ToolError::Internal(
        "failed to create exclusive 0700 temporary directory".to_string(),
    ))
}

fn random_u64() -> u64 {
    if let Ok(mut f) = File::open("/dev/urandom") {
        let mut bytes = [0u8; 8];
        if f.read_exact(&mut bytes).is_ok() {
            return u64::from_ne_bytes(bytes);
        }
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    nanos.wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

pub fn snapshot_run_ids(home: &Path) -> HashSet<String> {
    let mut set = HashSet::new();
    for name in list_dir_names(&home.join("incoming")) {
        if is_run_id(&name) {
            set.insert(name);
        }
    }
    for hash in list_dir_names(&home.join("runs")) {
        if is_hash(&hash) {
            for name in list_dir_names(&home.join("runs").join(&hash)) {
                if is_run_id(&name) {
                    set.insert(name);
                }
            }
        }
    }
    set
}

pub fn poll_child_run_id(home: &Path, pid: u32, before: &HashSet<String>) -> String {
    let pid_str = pid.to_string();
    let pid_prefix = format!("{pid_str}-");
    for _ in 0..50 {
        let current = snapshot_run_ids(home);
        for cand in current {
            if before.contains(&cand) {
                continue;
            }
            if let Some((_, rest)) = cand.split_once("Z-") {
                if rest == pid_str || rest.starts_with(&pid_prefix) {
                    return cand;
                }
            }
        }
        thread::sleep(Duration::from_millis(20));
    }
    String::new()
}

fn list_dir_names(dir: &Path) -> Vec<String> {
    let Ok(rd) = fs::read_dir(dir) else {
        return Vec::new();
    };
    rd.filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect()
}
