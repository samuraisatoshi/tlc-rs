use std::collections::VecDeque;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use tla_msg::sink::{Stream, Tee};

const MAX_HEAD_LINES: usize = 2048;
const MAX_TAIL_LINES: usize = 2048;

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
struct RingLines {
    head: Vec<String>,
    tail: VecDeque<String>,
}

impl RingLines {
    fn push(&mut self, line: String) {
        if self.head.len() < MAX_HEAD_LINES {
            self.head.push(line);
            return;
        }
        if self.tail.len() == MAX_TAIL_LINES {
            self.tail.pop_front();
        }
        self.tail.push_back(line);
    }

    fn to_vec(&self) -> Vec<String> {
        let mut out = Vec::with_capacity(self.head.len() + self.tail.len());
        out.extend(self.head.iter().cloned());
        out.extend(self.tail.iter().cloned());
        out
    }
}

#[derive(Default)]
struct CapturedRing {
    stdout: RingLines,
    stderr: RingLines,
}

#[derive(Clone, Default)]
pub struct Collector {
    lines: Arc<Mutex<CapturedRing>>,
    mermaid: Option<tla_check::MermaidCollector>,
}

#[derive(Default)]
pub struct Captured {
    pub stdout: Vec<String>,
    pub stderr: Vec<String>,
}

impl Collector {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn for_ux(ux: &super::Requested) -> Self {
        Self {
            lines: Arc::default(),
            mermaid: ux
                .dump_mermaid_active()
                .then(|| tla_check::MermaidCollector::new(ux.effective_dump_mermaid_max())),
        }
    }

    pub fn mermaid(&self) -> Option<tla_check::MermaidCollector> {
        self.mermaid.clone()
    }

    pub fn tee(&self) -> Box<dyn Tee> {
        Box::new(CollectorTee(Arc::clone(&self.lines)))
    }

    pub fn snapshot(&self) -> Captured {
        let guard = self
            .lines
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        Captured {
            stdout: guard.stdout.to_vec(),
            stderr: guard.stderr.to_vec(),
        }
    }
}

struct CollectorTee(Arc<Mutex<CapturedRing>>);

impl Tee for CollectorTee {
    fn line(&mut self, stream: Stream, text: &str) {
        let mut guard = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let target = match stream {
            Stream::Out => &mut guard.stdout,
            Stream::Err => &mut guard.stderr,
        };
        if text.is_empty() {
            target.push(String::new());
            return;
        }
        for part in text.lines() {
            target.push(part.to_string());
        }
    }
}

pub struct ChainedTee {
    first: Box<dyn Tee>,
    second: Box<dyn Tee>,
}

impl ChainedTee {
    pub fn boxed(first: Box<dyn Tee>, second: Box<dyn Tee>) -> Box<dyn Tee> {
        Box::new(Self { first, second })
    }
}

impl Tee for ChainedTee {
    fn line(&mut self, stream: Stream, text: &str) {
        self.first.line(stream, text);
        self.second.line(stream, text);
    }
}

pub fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    use std::io::Write as _;
    if fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(format!("refusing symlink target {}", path.display()));
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    let fname = path
        .file_name()
        .map_or_else(|| "tlcrs".to_string(), |n| n.to_string_lossy().into_owned());
    let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".{fname}.{}.{seq}.tmp", std::process::id()));
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|e| format!("cannot create temp {}: {e}", tmp.display()))?;
    f.write_all(content.as_bytes())
        .and_then(|()| f.sync_all())
        .and_then(|()| {
            drop(f);
            fs::rename(&tmp, path)
        })
        .map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("cannot write {}: {e}", path.display())
        })
}
