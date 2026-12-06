pub mod coach;
pub mod html;
pub mod parse;
pub mod render;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use tla_msg::sink::{self, Stream, Tee};

use crate::allocator;
use crate::history;
use crate::options::RunOptions;

pub const OPTION_LLM: &str = "--tlcrs-llm";
pub const ENV_LLM: &str = "TLCRS_LLM";
pub const OPTION_EXPLAIN: &str = "--tlcrs-explain";
pub const ENV_EXPLAIN: &str = "TLCRS_EXPLAIN";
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
pub enum ExplainTarget {
    #[default]
    Off,
    HumanStdout,
    LlmStdout,
    AutoStdout,
    File(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Requested {
    pub llm: Option<LlmTarget>,
    pub explain: Option<ExplainTarget>,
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

    pub fn apply_explain(&mut self, value: Option<&str>, source: &str) -> Result<(), String> {
        let target = match value {
            None | Some("1") | Some("on") | Some("human") | Some("stdout") | Some("-") => {
                ExplainTarget::HumanStdout
            }
            Some("llm") | Some("agent") => ExplainTarget::LlmStdout,
            Some("auto") => ExplainTarget::AutoStdout,
            Some("0") | Some("off") => ExplainTarget::Off,
            Some("") => {
                return Err(format!(
                    "Error: {source} requires 'human', 'llm', 'auto', 'off' or a file path."
                ))
            }
            Some(path) => ExplainTarget::File(PathBuf::from(path)),
        };
        self.explain = Some(target);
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
        if self.explain.is_none() {
            if let Some(raw) = lookup(ENV_EXPLAIN).filter(|s| !s.is_empty()) {
                self.apply_explain(Some(&raw), ENV_EXPLAIN)?;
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
            || matches!(
                self.explain,
                Some(
                    ExplainTarget::HumanStdout
                        | ExplainTarget::LlmStdout
                        | ExplainTarget::AutoStdout
                )
            )
    }

    pub fn active(&self) -> bool {
        matches!(self.llm, Some(LlmTarget::Stdout | LlmTarget::File(_)))
            || matches!(
                self.explain,
                Some(
                    ExplainTarget::HumanStdout
                        | ExplainTarget::LlmStdout
                        | ExplainTarget::AutoStdout
                        | ExplainTarget::File(_)
                )
            )
            || self.html.is_some()
    }
}

pub fn is_agent_environment() -> bool {
    const AGENT_VARS: &[&str] = &[
        "TLCRS_LLM",
        "ANTIGRAVITY_AGENT",
        "CLAUDECODE",
        "CODEX_SANDBOX",
        "CURSOR_TRACE_ID",
        "MCP_SERVER_NAME",
    ];
    AGENT_VARS.iter().any(|k| {
        std::env::var(k)
            .ok()
            .filter(|v| !v.is_empty() && v != "0" && v != "off")
            .is_some()
    })
}

pub fn emit(
    options: &RunOptions,
    collector: &Option<Collector>,
    recorder: &Option<history::recorder::Recorder>,
    started: Instant,
    fp_index: usize,
    seed: i64,
    finish: history::recorder::Finish,
) {
    let Some(collector) = collector else {
        return;
    };
    let captured = collector.snapshot();
    let cfg = options.config_file.as_deref().unwrap_or(&options.main_file);
    let ctx = parse::RunContext {
        spec: options.main_file.clone(),
        cfg: format!("{}.cfg", cfg.strip_suffix(".cfg").unwrap_or(cfg)),
        fp_index,
        seed,
        workers: options.workers,
        simulate: options.simulate,
        dfid: options.dfid,
        elapsed_ms: started.elapsed().as_millis(),
        run_id: recorder.as_ref().map(|r| r.id()),
        ram_bytes: allocator::live_bytes(),
        checkpoint_dir: tla_msg::telemetry::state().saved_checkpoint(),
        stage: tla_msg::telemetry::state().snapshot().stage.as_str(),
    };
    let digest = parse::build(&captured, finish.exit, finish.outcome, finish.limit, &ctx);
    let mut stdout_written = false;

    if let Some(target) = &options.llm_ux.llm {
        let text = render::render_5w2h(&digest);
        match target {
            LlmTarget::Off => {}
            LlmTarget::Stdout => {
                print_unmetered(&text);
                stdout_written = true;
            }
            LlmTarget::File(path) => {
                if let Err(err) = write_atomic(path, &text) {
                    eprintln!("tlc-rs: {err}");
                }
            }
        }
    }

    if let Some(target) = &options.llm_ux.explain {
        match target {
            ExplainTarget::Off => {}
            ExplainTarget::LlmStdout if !stdout_written => {
                print_unmetered(&render::render_5w2h(&digest));
            }
            ExplainTarget::AutoStdout if !stdout_written => {
                if is_agent_environment() {
                    print_unmetered(&render::render_5w2h(&digest));
                } else {
                    let coach = coach::build_coach(&digest);
                    print_unmetered(&coach::render_human(&digest, &coach));
                }
            }
            ExplainTarget::HumanStdout if !stdout_written => {
                let coach = coach::build_coach(&digest);
                print_unmetered(&coach::render_human(&digest, &coach));
            }
            ExplainTarget::File(path) => {
                let coach = coach::build_coach(&digest);
                let text = coach::render_human(&digest, &coach);
                if let Err(err) = write_atomic(path, &text) {
                    eprintln!("tlc-rs: {err}");
                }
            }
            _ => {}
        }
    }

    if let Some(path) = &options.llm_ux.html {
        let html = html::render_html(&digest);
        if let Err(err) = write_atomic(path, &html) {
            eprintln!("tlc-rs: {err}");
        }
    }
}

fn print_unmetered(text: &str) {
    sink::set_tee(None);
    sink::set_echo(true);
    tla_msg::limits::unmetered(|| {
        for line in text.lines() {
            sink::println(line);
        }
    });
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
