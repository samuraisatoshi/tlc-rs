pub mod coach;
pub mod html;
pub mod json;
pub mod mermaid;
pub mod parse;
pub mod render;
pub mod trace;

use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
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
pub const OPTION_TRACE_JSON: &str = "--tlcrs-trace-json";
pub const ENV_TRACE_JSON: &str = "TLCRS_TRACE_JSON";
pub const OPTION_MERMAID: &str = "--tlcrs-mermaid";
pub const ENV_MERMAID: &str = "TLCRS_MERMAID";

const MAX_HEAD_LINES: usize = 2048;
const MAX_TAIL_LINES: usize = 2048;

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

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
    pub trace_json: Option<LlmTarget>,
    pub mermaid: Option<LlmTarget>,
    pub translate: Option<bool>,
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

    pub fn apply_trace_json(&mut self, value: Option<&str>, source: &str) -> Result<(), String> {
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
        self.trace_json = Some(target);
        Ok(())
    }

    pub fn apply_mermaid(&mut self, value: Option<&str>, source: &str) -> Result<(), String> {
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
        self.mermaid = Some(target);
        Ok(())
    }

    pub fn apply_translate(&mut self, value: Option<&str>, source: &str) -> Result<(), String> {
        let enabled = match value {
            None | Some("1") | Some("on") | Some("true") => true,
            Some("0") | Some("off") | Some("false") => false,
            Some(_) => return Err(format!("Error: {source} requires 'on', 'off', '1' or '0'.")),
        };
        self.translate = Some(enabled);
        Ok(())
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
        if self.trace_json.is_none() {
            if let Some(raw) = lookup(ENV_TRACE_JSON).filter(|s| !s.is_empty()) {
                self.apply_trace_json(Some(&raw), ENV_TRACE_JSON)?;
            }
        }
        if self.mermaid.is_none() {
            if let Some(raw) = lookup(ENV_MERMAID).filter(|s| !s.is_empty()) {
                self.apply_mermaid(Some(&raw), ENV_MERMAID)?;
            }
        }
        if self.translate.is_none() {
            if let Some(raw) = lookup(crate::pcal_cmd::ENV_TRANSLATE).filter(|s| !s.is_empty()) {
                self.apply_translate(Some(&raw), crate::pcal_cmd::ENV_TRANSLATE)?;
            }
        }
        Ok(())
    }

    pub fn suppress_stdout(&self) -> bool {
        matches!(self.llm, Some(LlmTarget::Stdout))
            || matches!(self.trace_json, Some(LlmTarget::Stdout))
            || matches!(self.mermaid, Some(LlmTarget::Stdout))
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
                self.trace_json,
                Some(LlmTarget::Stdout | LlmTarget::File(_))
            )
            || matches!(self.mermaid, Some(LlmTarget::Stdout | LlmTarget::File(_)))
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
        "ANTIGRAVITY_CLI_ALIAS",
        "CLAUDECODE",
        "CLAUDE_CODE_ENTRYPOINT",
        "OPENCODE",
        "OPENCODE_CLIENT",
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
    let tel = tla_msg::telemetry::state();
    let stage = if finish.outcome == "stopped" {
        tel.last_active_stage().as_str()
    } else {
        tel.snapshot().stage.as_str()
    };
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
        ram_bytes: allocator::live_bytes().max(tel.peak_ram_bytes()),
        checkpoint_dir: tel.saved_checkpoint(),
        stage,
    };
    let digest = parse::build(&captured, finish.exit, finish.outcome, finish.limit, &ctx);
    let mut stdout_written = false;

    if let Some(target) = &options.llm_ux.llm {
        let text = render::render_5w2h(&digest);
        match target {
            LlmTarget::Off => {}
            LlmTarget::Stdout => {
                print_final_stdout(&text);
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
                print_final_stdout(&render::render_5w2h(&digest));
                stdout_written = true;
            }
            ExplainTarget::AutoStdout if !stdout_written => {
                if is_agent_environment() {
                    print_final_stdout(&render::render_5w2h(&digest));
                } else {
                    let coach = coach::build_coach(&digest);
                    print_final_stdout(&coach::render_human(&digest, &coach));
                }
                stdout_written = true;
            }
            ExplainTarget::HumanStdout if !stdout_written => {
                let coach = coach::build_coach(&digest);
                print_final_stdout(&coach::render_human(&digest, &coach));
                stdout_written = true;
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

    if let Some(target) = &options.llm_ux.trace_json {
        let js = json::render_trace_json(&digest);
        match target {
            LlmTarget::Off => {}
            LlmTarget::Stdout if !stdout_written => {
                print_final_stdout(&js);
                stdout_written = true;
            }
            LlmTarget::Stdout => {}
            LlmTarget::File(path) => {
                if let Err(err) = write_atomic(path, &js) {
                    eprintln!("tlc-rs: {err}");
                }
            }
        }
    }

    if let Some(target) = &options.llm_ux.mermaid {
        let mmd = mermaid::render_mermaid(&digest);
        match target {
            LlmTarget::Off => {}
            LlmTarget::Stdout if !stdout_written => {
                print_final_stdout(&mmd);
            }
            LlmTarget::Stdout => {}
            LlmTarget::File(path) => {
                if let Err(err) = write_atomic(path, &mmd) {
                    eprintln!("tlc-rs: {err}");
                }
            }
        }
    }
}

fn print_final_stdout(text: &str) {
    sink::set_tee(None);
    sink::set_quiet(false);
    sink::set_echo(true);
    if tla_msg::limits::stopped() {
        tla_msg::limits::unmetered(|| {
            for line in text.lines() {
                sink::println(line);
            }
        });
    } else {
        for line in text.lines() {
            sink::println(line);
        }
    }
}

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
