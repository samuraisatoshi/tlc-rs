use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::cli::options::{usage, Options};
use crate::domain::errors::{Result, XtaskError};

mod cases;

pub(super) const SOUNDNESS_CHECK_FLAGS: &[&str] = &["jar", "binary", "java", "work", "skip-jar"];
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
    work: PathBuf,
    pub(super) skip_jar: bool,
}

impl Ctx {
    pub(super) fn write_case(&self, id: &str, files: &[(&str, &str)]) -> Result<PathBuf> {
        let dir = self.work.join(id);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).map_err(|e| XtaskError::io("mkdir soundness case", e))?;
        for (name, body) in files {
            fs::write(dir.join(name), body)
                .map_err(|e| XtaskError::io(format!("write {name}"), e))?;
        }
        Ok(dir)
    }

    pub(super) fn run_rs(
        &self,
        dir: &Path,
        cfg: &str,
        tla: &str,
        extra: &[&str],
    ) -> Result<RunOut> {
        let mut cmd = Command::new(&self.bin);
        cmd.current_dir(dir)
            .args(extra)
            .args(["-workers", "1", "-cleanup", "-config", cfg, tla]);
        cmd.env_remove("TLCRS_EXT");
        cmd.env_remove("TLCRS_CHECK_MACHINE_CLOSURE");
        exec_cmd(cmd, "tlc-rs")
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

pub(super) fn soundness_check(opts: &Options) -> Result<()> {
    let jar = PathBuf::from(opts.get("jar").unwrap_or(".refs/tla2tools-1.8.0.jar"));
    let bin = PathBuf::from(opts.get("binary").unwrap_or("target/release/tlc-rs"));
    let work = PathBuf::from(opts.get("work").unwrap_or(".oracle-out/soundness-check"));
    let skip_jar = matches!(opts.get("skip-jar"), Some("1" | "true" | "yes"));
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
    let work = if work.is_absolute() {
        work
    } else {
        std::env::current_dir()
            .map_err(|e| XtaskError::io("current_dir", e))?
            .join(work)
    };
    let ctx = Ctx {
        java: detect_java(opts.get("java")),
        jar,
        bin,
        work,
        skip_jar,
    };
    let all = cases::all_cases();
    let mut passed = 0usize;
    let mut failures = Vec::new();
    for (id, func) in &all {
        match func(&ctx)? {
            Ok(detail) => {
                passed += 1;
                println!("OK   {id}: {detail}");
            }
            Err(detail) => {
                println!("FAIL {id}: {detail}");
                failures.push(format!("{id}: {detail}"));
            }
        }
    }
    let _ = fs::remove_dir_all(&ctx.work);
    if !failures.is_empty() {
        return Err(XtaskError::Process(format!(
            "SOUNDNESS_CHECK_FAIL {passed}/{}\n{}",
            all.len(),
            failures.join("\n")
        )));
    }
    println!("SOUNDNESS_CHECK_OK {passed}/{}", all.len());
    Ok(())
}

#[cfg(test)]
use cases::all_cases;

#[cfg(test)]
mod tests;
