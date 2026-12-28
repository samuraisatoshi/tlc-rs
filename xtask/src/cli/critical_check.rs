use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::cli::options::{usage, Options};
use crate::domain::errors::{Result, XtaskError};

mod cases;

pub(super) const CRITICAL_CHECK_FLAGS: &[&str] = &[
    "jar",
    "binary",
    "ext-binary",
    "java",
    "work",
    "skip-jar",
    "filter",
];
pub(super) const WARN_2279: &str = "Declaring symmetry during liveness checking is dangerous";

pub(super) struct RunOut {
    pub(super) code: i32,
    pub(super) stdout: String,
    pub(super) stderr: String,
}

pub(super) struct Ctx {
    java: String,
    jar: PathBuf,
    bin: PathBuf,
    pub(super) ext_bin: Option<PathBuf>,
    work: PathBuf,
    pub(super) corpus_root: PathBuf,
    pub(super) skip_jar: bool,
}

impl Ctx {
    pub(super) fn stage_domain(&self, case_id: &str, domain: &str) -> Result<PathBuf> {
        let src = self.corpus_root.join(domain);
        let dir = self.work.join(case_id);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).map_err(|e| XtaskError::io("mkdir critical case", e))?;
        let entries = fs::read_dir(&src)
            .map_err(|e| XtaskError::io(format!("read_dir {}", src.display()), e))?;
        for entry in entries {
            let entry = entry.map_err(|e| XtaskError::io("read_dir entry", e))?;
            let path = entry.path();
            let ext = path.extension().and_then(|s| s.to_str());
            if matches!(ext, Some("tla" | "cfg")) {
                let target = dir.join(entry.file_name());
                fs::copy(&path, &target)
                    .map_err(|e| XtaskError::io(format!("copy {}", path.display()), e))?;
            }
        }
        Ok(dir)
    }

    pub(super) fn run_rs(
        &self,
        dir: &Path,
        cfg: &str,
        tla: &str,
        workers: &str,
        engine: Option<&str>,
        extra: &[&str],
    ) -> Result<RunOut> {
        run_tlcrs_bin(&self.bin, "tlc-rs", dir, cfg, tla, workers, engine, extra)
    }

    pub(super) fn run_ext(
        &self,
        ext_bin: &Path,
        dir: &Path,
        cfg: &str,
        tla: &str,
        extra: &[&str],
    ) -> Result<RunOut> {
        run_tlcrs_bin(ext_bin, "tlc-rs-ext", dir, cfg, tla, "1", None, extra)
    }

    pub(super) fn run_jar(
        &self,
        dir: &Path,
        cfg: &str,
        tla: &str,
        extra: &[&str],
    ) -> Result<RunOut> {
        let mut cmd = Command::new(&self.java);
        cmd.current_dir(dir)
            .args(["-cp", &self.jar.to_string_lossy(), "tlc2.TLC"])
            .args(extra)
            .args(["-workers", "1", "-cleanup", "-config", cfg, tla]);
        exec_cmd(cmd, "java")
    }
}

#[allow(clippy::too_many_arguments)]
fn run_tlcrs_bin(
    bin: &Path,
    label: &str,
    dir: &Path,
    cfg: &str,
    tla: &str,
    workers: &str,
    engine: Option<&str>,
    extra: &[&str],
) -> Result<RunOut> {
    let mut cmd = Command::new(bin);
    cmd.current_dir(dir)
        .args(extra)
        .args(["-workers", workers, "-cleanup", "-config", cfg, tla]);
    cmd.env_remove("TLCRS_EXT");
    cmd.env_remove("TLCRS_CHECK_MACHINE_CLOSURE");
    cmd.env_remove("TLCRS_AUDIT_STRICT");
    cmd.env_remove("TLCRS_ENGINE");
    if let Some(eng) = engine {
        cmd.env("TLCRS_ENGINE", eng);
    }
    exec_cmd(cmd, label)
}

fn exec_cmd(mut cmd: Command, label: &str) -> Result<RunOut> {
    let out = cmd.output().map_err(|e| XtaskError::Spawn {
        context: label.to_string(),
        source: e,
    })?;
    Ok(RunOut {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    })
}

fn detect_java(explicit: Option<&str>) -> String {
    if let Some(j) = explicit {
        return j.to_string();
    }
    for cand in [
        "/opt/homebrew/opt/openjdk@21/bin/java",
        "/opt/homebrew/opt/openjdk/bin/java",
        "java",
    ] {
        let ok = Command::new(cand)
            .arg("-version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if ok {
            return cand.to_string();
        }
    }
    "java".to_string()
}

fn resolve_ext_bin(explicit: Option<&str>) -> Result<Option<PathBuf>> {
    if let Some(raw) = explicit {
        let path = PathBuf::from(raw);
        if !path.is_file() {
            return Err(usage(format!("ext-binary not found: {}", path.display())));
        }
        return fs::canonicalize(&path)
            .map(Some)
            .map_err(|e| XtaskError::io("canonicalize ext-binary", e));
    }
    let default = PathBuf::from("ext/target/release/tlc-rs-ext");
    if default.is_file() {
        return fs::canonicalize(&default)
            .map(Some)
            .map_err(|e| XtaskError::io("canonicalize ext-binary", e));
    }
    Ok(None)
}

pub(super) fn parse_totals(stdout: &str) -> Option<(u64, u64)> {
    for line in stdout.lines().rev() {
        if let Some(rest) = line.strip_suffix(" states left on queue.") {
            let (head, _) = rest.rsplit_once(", ")?;
            let (gen_s, dist_s) = head.split_once(" states generated, ")?;
            let dist_s = dist_s.strip_suffix(" distinct states found")?;
            let gen = gen_s.trim().replace(',', "").parse().ok()?;
            let dist = dist_s.trim().replace(',', "").parse().ok()?;
            return Some((gen, dist));
        }
    }
    None
}

pub(super) fn has_warn_2279(out: &RunOut) -> bool {
    out.stdout.contains(WARN_2279) || out.stderr.contains(WARN_2279)
}

pub(super) fn critical_check(opts: &Options) -> Result<()> {
    let jar = PathBuf::from(opts.get("jar").unwrap_or(".refs/tla2tools-1.8.0.jar"));
    let bin = PathBuf::from(opts.get("binary").unwrap_or("target/release/tlc-rs"));
    let work = PathBuf::from(opts.get("work").unwrap_or(".oracle-out/critical-check"));
    let skip_jar = matches!(opts.get("skip-jar"), Some("1" | "true" | "yes"));
    let filter = opts.get("filter");
    if !bin.is_file() {
        return Err(usage(format!("binary not found: {}", bin.display())));
    }
    if !skip_jar && !jar.is_file() {
        return Err(usage(format!("jar not found: {}", jar.display())));
    }
    let bin = fs::canonicalize(&bin).map_err(|e| XtaskError::io("canonicalize binary", e))?;
    let jar = if skip_jar {
        jar
    } else {
        fs::canonicalize(&jar).map_err(|e| XtaskError::io("canonicalize jar", e))?
    };
    let ext_bin = resolve_ext_bin(opts.get("ext-binary"))?;
    let cwd = std::env::current_dir().map_err(|e| XtaskError::io("current_dir", e))?;
    let work = if work.is_absolute() {
        work
    } else {
        cwd.join(work)
    };
    let ctx = Ctx {
        java: detect_java(opts.get("java")),
        jar,
        bin,
        ext_bin,
        work,
        corpus_root: cwd.join("corpus/safety-critical"),
        skip_jar,
    };
    let all = cases::all_cases();
    let selected: Vec<_> = all
        .into_iter()
        .filter(|case| filter.is_none_or(|f| case.id.contains(f)))
        .collect();
    if selected.is_empty() {
        return Err(usage("filter matched zero critical-check cases"));
    }
    let mut passed = 0usize;
    let mut failures = Vec::new();
    for case in &selected {
        match (case.run)(&ctx, case.spec)? {
            Ok(detail) => {
                passed += 1;
                println!("OK   {}: {}", case.id, detail);
            }
            Err(detail) => {
                println!("FAIL {}: {}", case.id, detail);
                failures.push(format!("{}: {}", case.id, detail));
            }
        }
    }
    let _ = fs::remove_dir_all(&ctx.work);
    if !failures.is_empty() {
        return Err(XtaskError::Process(format!(
            "CRITICAL_CHECK_FAIL {passed}/{}\n{}",
            selected.len(),
            failures.join("\n")
        )));
    }
    println!("CRITICAL_CHECK_OK {passed}/{}", selected.len());
    Ok(())
}

#[cfg(test)]
use cases::{all_cases, DOMAINS};

#[cfg(test)]
mod tests;
