pub mod html;
pub mod parse;
pub mod render;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use tla_msg::sink::{Stream, Tee};

pub const OPTION_LLM: &str = "--tlcrs-llm";
pub const ENV_LLM: &str = "TLCRS_LLM";
pub const OPTION_HTML: &str = "--tlcrs-report-html";
pub const ENV_HTML: &str = "TLCRS_REPORT_HTML";

const MAX_CAPTURED_LINES: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum LlmTarget {
    #[default]
    Off,
    Stdout,
    File(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Requested {
    pub llm: Option<LlmTarget>,
    pub html: Option<PathBuf>,
}

impl Requested {
    pub fn apply_llm(&mut self, value: Option<&str>, source: &str) -> Result<(), String> {
        let target = match value {
            None | Some("1") | Some("on") | Some("stdout") | Some("-") => LlmTarget::Stdout,
            Some("0") | Some("off") => LlmTarget::Off,
            Some("") => {
                return Err(format!(
                    "Error: {source} requires 'on', 'off', 'stdout' or a file path."
                ))
            }
            Some(path) => LlmTarget::File(PathBuf::from(path)),
        };
        self.llm = Some(target);
        Ok(())
    }

    pub fn apply_html(&mut self, value: Option<&str>, source: &str) -> Result<(), String> {
        match value {
            Some("") | None => Err(format!("Error: expect a file path for {source}.")),
            Some("off") | Some("0") => {
                self.html = None;
                Ok(())
            }
            Some(path) => {
                self.html = Some(PathBuf::from(path));
                Ok(())
            }
        }
    }

    pub fn fill_from_environment(
        &mut self,
        lookup: &dyn Fn(&str) -> Option<String>,
    ) -> Result<(), String> {
        if self.llm.is_none() {
            if let Some(raw) = lookup(ENV_LLM).filter(|s| !s.is_empty()) {
                self.apply_llm(Some(&raw), ENV_LLM)?;
            }
        }
        if self.html.is_none() {
            if let Some(raw) = lookup(ENV_HTML).filter(|s| !s.is_empty()) {
                self.apply_html(Some(&raw), ENV_HTML)?;
            }
        }
        Ok(())
    }

    pub fn suppress_stdout(&self) -> bool {
        matches!(self.llm, Some(LlmTarget::Stdout))
    }

    pub fn active(&self) -> bool {
        matches!(self.llm, Some(LlmTarget::Stdout | LlmTarget::File(_))) || self.html.is_some()
    }
}

#[derive(Clone, Default)]
pub struct Collector {
    lines: Arc<Mutex<Captured>>,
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

    pub fn tee(&self) -> Box<dyn Tee> {
        Box::new(CollectorTee(Arc::clone(&self.lines)))
    }

    pub fn snapshot(&self) -> Captured {
        let guard = self
            .lines
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        Captured {
            stdout: guard.stdout.clone(),
            stderr: guard.stderr.clone(),
        }
    }
}

struct CollectorTee(Arc<Mutex<Captured>>);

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
            if target.len() < MAX_CAPTURED_LINES {
                target.push(String::new());
            }
            return;
        }
        for part in text.lines() {
            if target.len() < MAX_CAPTURED_LINES {
                target.push(part.to_string());
            }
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
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)
            .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, content)
        .and_then(|()| fs::rename(&tmp, path))
        .map_err(|e| format!("cannot write {}: {e}", path.display()))
}
