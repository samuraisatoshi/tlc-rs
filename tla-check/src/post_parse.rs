use std::fs;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use tla_msg::sink;
use tla_sema::audit::{audit_spec, ModelConfig};
use tla_sema::directives::parse_directives_if_ext;
use tla_sema::graph::Nid;
use tla_sema::history_soundness::check_directives_and_history;
use tla_sema::ontology_extract::extract_spec_ontology;
use tla_sema::ontology_port::active_ontology_port;
use tla_sema::sema::Sema;

use crate::options::ProcessOptions;

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

pub(crate) fn run(
    tla_path: &Path,
    sema: &mut Sema,
    root_mod: Nid,
    config: &ModelConfig,
    has_pcal: bool,
    options: &ProcessOptions,
) -> Result<(), String> {
    if options.ext.ext {
        check_native_directives(tla_path, sema, root_mod, config)?;
    }

    if options.ext.audit_warn && options.warnings && !options.tool {
        let report = audit_spec(sema, root_mod, Some(config), has_pcal);
        if !report.findings.is_empty() {
            sink::eprintln(&format!(
                "Warning: static audit found {} issue(s) (non-blocking; suppress with --tlcrs-audit=off or -nowarning; fail CI with --tlcrs-audit-strict):",
                report.findings.len()
            ));
            for finding in &report.findings {
                sink::eprintln(&format!(
                    "  - [{}] {}: {}",
                    finding.code.as_str(),
                    finding.symbol,
                    finding.detail
                ));
            }
        }
    }

    if options.ext.ontology_turtle.is_none() && options.ext.ontology_lean.is_none() {
        return Ok(());
    }
    if let (Some(ttl), Some(lean)) = (&options.ext.ontology_turtle, &options.ext.ontology_lean) {
        if ttl == lean {
            return Err(format!(
                "Cannot write both Turtle and Lean 4 outputs to the same path: {}",
                ttl.display()
            ));
        }
    }
    let graph = extract_spec_ontology(sema, root_mod, Some(config));
    let port = active_ontology_port();
    if let Some(path) = &options.ext.ontology_turtle {
        let export = port.export_turtle(&graph.triples)?;
        write_atomic(path, &export.body)
            .map_err(|err| format!("cannot write --tlcrs-ontology-turtle file: {err}"))?;
    }
    if let Some(path) = &options.ext.ontology_lean {
        let export = port.export_lean4(&graph)?;
        write_atomic(path, &export.body)
            .map_err(|err| format!("cannot write --tlcrs-ontology-lean file: {err}"))?;
    }
    Ok(())
}

pub(crate) fn write_atomic(path: &Path, body: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let id = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let file_name = path
        .file_name()
        .map_or_else(|| "out".to_string(), |n| n.to_string_lossy().into_owned());
    let temp = path.with_file_name(format!(".{file_name}.{pid}.{id}.tmp"));
    if let Err(err) = fs::write(&temp, body) {
        let _ = fs::remove_file(&temp);
        return Err(err);
    }
    if let Err(err) = fs::rename(&temp, path) {
        let _ = fs::remove_file(&temp);
        return Err(err);
    }
    Ok(())
}

fn check_native_directives(
    tla_path: &Path,
    sema: &mut Sema,
    root_mod: Nid,
    config: &ModelConfig,
) -> Result<(), String> {
    let Ok(source) = fs::read_to_string(tla_path) else {
        return Ok(());
    };
    if !source.contains('@') {
        return Ok(());
    }
    let parsed = parse_directives_if_ext(&source, true);
    if !parsed.errors.is_empty() {
        let mut msg = String::from("Native directive error:");
        for err in &parsed.errors {
            msg.push_str(&format!(
                "\n  - line {} [{}] {}",
                err.line, err.code, err.detail
            ));
        }
        return Err(msg);
    }
    if parsed.directives.is_empty() {
        return Ok(());
    }
    let report = check_directives_and_history(sema, root_mod, Some(config), &parsed.directives);
    if !report.violations.is_empty() {
        let mut msg = String::from("Directive or history soundness violation:");
        for v in &report.violations {
            msg.push_str(&format!("\n  - [{}] {}: {}", v.code, v.symbol, v.detail));
        }
        return Err(msg);
    }
    Ok(())
}
