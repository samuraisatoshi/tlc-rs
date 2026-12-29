use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::time::Instant;

use tla_msg::sink;
use tla_sema::audit::{audit_spec, parse_config, AuditFinding, AuditReport, AuditStatus};
use tla_sema::spec::{has_pluscal_algorithm, LoaderConfig, Spec, Verdict};

use crate::llm::json::json_escape;
use crate::llm::parse::clean_field;
use crate::llm::trace::shell_arg;
use crate::llm::{self, LlmTarget};
use crate::options::RunOptions;
use crate::pcal_cmd::{self, resolve_tla_path};
use crate::request::standard_modules_location;
use crate::sany_cmd::render::{
    absolute_parent, first_meaningful_error, resolve_cfg, CfgResolution,
};
use crate::subcmd::emit_subcmd_output;

pub const EXIT_AUDIT_WEAK: i32 = 5;

struct AuditPayload {
    verdict: &'static str,
    exit: i32,
    why: String,
    cfg_display: String,
    spec_display: String,
    variables: Vec<String>,
    constants: Vec<String>,
    invariants: Vec<String>,
    properties: Vec<String>,
    findings: Vec<AuditFinding>,
    stdout_text: String,
    stderr_text: String,
}

pub fn run_preflight(options: &RunOptions) -> i32 {
    let (payload, tla_path, started) = evaluate_audit(options);
    finish_audit(options, &tla_path, payload, started.elapsed().as_millis())
}

pub fn run_strict_gate(options: &RunOptions) -> Option<i32> {
    let (payload, tla_path, started) = evaluate_audit(options);
    if payload.exit == 0 {
        return None;
    }
    Some(finish_audit(
        options,
        &tla_path,
        payload,
        started.elapsed().as_millis(),
    ))
}

fn evaluate_audit(options: &RunOptions) -> (AuditPayload, std::path::PathBuf, Instant) {
    let started = Instant::now();
    let tla_path = resolve_tla_path(&options.main_file);
    let spec_display = tla_path.file_name().map_or_else(
        || options.main_file.clone(),
        |n| n.to_string_lossy().into_owned(),
    );
    let root_name = tla_path.file_stem().map_or_else(
        || options.main_file.clone(),
        |s| s.to_string_lossy().into_owned(),
    );
    let spec_dir = absolute_parent(&tla_path);

    if options.llm_ux.translate == Some(true) {
        if let Err(err) = pcal_cmd::translate_for_run(&options.main_file) {
            let payload = error_payload(
                "SYNTAX_OR_SEMA_ERROR",
                150,
                err.clone(),
                spec_display,
                "-".to_string(),
                String::new(),
                err,
            );
            return (payload, tla_path, started);
        }
    }

    if !tla_path.is_file() {
        let msg = format!("Cannot find TLA+ module file {}.", tla_path.display());
        let payload = error_payload(
            "SYNTAX_OR_SEMA_ERROR",
            150,
            msg.clone(),
            spec_display,
            "-".to_string(),
            String::new(),
            format!("Error: {msg}"),
        );
        return (payload, tla_path, started);
    }

    let resolved_cfg = resolve_cfg(&tla_path, &root_name, options.config_file.as_deref());
    let (cfg_display, parsed_cfg) = match resolved_cfg {
        CfgResolution::MissingExplicit { display, .. } => {
            let msg = format!(
                "TLC encountered the following error when trying to read the configuration file {display}: File not found."
            );
            let payload = error_payload(
                "CONFIG_ERROR",
                151,
                msg.clone(),
                spec_display,
                display,
                format!("Error: {msg}"),
                String::new(),
            );
            return (payload, tla_path, started);
        }
        CfgResolution::Present { path, display } => {
            let text = match fs::read_to_string(&path) {
                Ok(t) => t,
                Err(e) => {
                    let msg = format!("Cannot read {display}: {e}");
                    let payload = error_payload(
                        "CONFIG_ERROR",
                        151,
                        msg.clone(),
                        spec_display,
                        display,
                        format!("Error: {msg}"),
                        String::new(),
                    );
                    return (payload, tla_path, started);
                }
            };
            match parse_config(&text) {
                Ok(cfg) => (display, Some(cfg)),
                Err(failure) => {
                    let payload = error_payload(
                        "CONFIG_ERROR",
                        151,
                        failure.message.clone(),
                        spec_display,
                        display,
                        format!("Error: {}", failure.message),
                        String::new(),
                    );
                    return (payload, tla_path, started);
                }
            }
        }
        CfgResolution::None => ("-".to_string(), None),
    };

    let alone = tla_intern::exclusive();
    if alone.is_outermost() {
        tla_intern::reset();
    }
    let mut loader = LoaderConfig::oracle(spec_dir);
    loader.library_dirs = options.library_dirs.clone();
    let std_loc = standard_modules_location();
    loader.standard_dir_display = std_loc.clone();
    loader.library_path_display =
        LoaderConfig::format_library_path_display(&loader.library_dirs, &std_loc);
    let mut spec = Spec::new(loader, &root_name);
    spec.validate_parse_units = true;
    let verdict = spec.run_front_end();
    let ok = matches!(verdict, Verdict::Accepted)
        && spec.init_errors.is_success()
        && spec.parse_errors.is_success()
        && spec.sema.errors.is_success();
    if !ok {
        let combined = format!("{}\n{}", spec.err, spec.out);
        let detail = first_meaningful_error(&combined).unwrap_or_else(|| {
            format!("SANY front-end rejected {root_name} ({}).", verdict.text())
        });
        let payload = error_payload(
            "SYNTAX_OR_SEMA_ERROR",
            150,
            detail,
            spec_display,
            cfg_display,
            spec.out,
            spec.err,
        );
        drop(alone);
        return (payload, tla_path, started);
    }

    let Some(root_mod) = spec.sema.modules.root else {
        let payload = error_payload(
            "SYNTAX_OR_SEMA_ERROR",
            150,
            format!("Missing root module {root_name}."),
            spec_display,
            cfg_display,
            spec.out,
            spec.err,
        );
        drop(alone);
        return (payload, tla_path, started);
    };
    let has_pcal = fs::read_to_string(&tla_path)
        .ok()
        .is_some_and(|t| has_pluscal_algorithm(&t));
    let report = audit_spec(&mut spec.sema, root_mod, parsed_cfg.as_ref(), has_pcal);
    drop(alone);

    let payload = from_report(spec_display, cfg_display, report);
    (payload, tla_path, started)
}

fn error_payload(
    verdict: &'static str,
    exit: i32,
    why: String,
    spec_display: String,
    cfg_display: String,
    stdout_text: String,
    stderr_text: String,
) -> AuditPayload {
    AuditPayload {
        verdict,
        exit,
        why,
        cfg_display,
        spec_display,
        variables: Vec::new(),
        constants: Vec::new(),
        invariants: Vec::new(),
        properties: Vec::new(),
        findings: Vec::new(),
        stdout_text,
        stderr_text,
    }
}

fn from_report(spec_display: String, cfg_display: String, report: AuditReport) -> AuditPayload {
    let count = report.findings.len();
    let (exit, why) = match report.status {
        AuditStatus::Pass => (
            0,
            format!(
                "Static pre-proof audit passed with 0 findings ({} vars, {} invariants, {} properties).",
                report.variables.len(),
                report.invariants.len(),
                report.properties.len()
            ),
        ),
        AuditStatus::QualityWeak => (
            EXIT_AUDIT_WEAK,
            format!("Static pre-proof audit found {count} quality issue(s)."),
        ),
    };
    let mut stdout_text = String::new();
    for finding in &report.findings {
        let _ = writeln!(
            stdout_text,
            "[{}] {}: {} | Fix: {}",
            finding.code.as_str(),
            finding.symbol,
            finding.detail,
            finding.remediation
        );
    }
    let _ = writeln!(
        stdout_text,
        "Static pre-proof audit completed: {count} findings (proof=no)."
    );
    AuditPayload {
        verdict: report.status.as_str(),
        exit,
        why,
        cfg_display,
        spec_display,
        variables: report.variables,
        constants: report.constants,
        invariants: report.invariants,
        properties: report.properties,
        findings: report.findings,
        stdout_text,
        stderr_text: String::new(),
    }
}

fn finish_audit(
    options: &RunOptions,
    tla_path: &Path,
    payload: AuditPayload,
    elapsed_ms: u128,
) -> i32 {
    let spec_arg = shell_arg(&tla_path.display().to_string());
    let audit_flag = if options.ext.audit_strict_enabled() {
        "--tlcrs-audit-strict"
    } else {
        "--tlcrs-audit"
    };
    let how = match payload.exit {
        0 => format!("Run model checking: tlc-rs --tlcrs-llm -coverage 1 {spec_arg}."),
        EXIT_AUDIT_WEAK => {
            format!("Fix listed audit findings and re-run tlc-rs {audit_flag} {spec_arg}.")
        }
        151 => format!(
            "Fix configuration file {} and re-run tlc-rs {audit_flag} {spec_arg}.",
            payload.cfg_display
        ),
        _ => {
            format!("Fix TLA+ syntax or semantic errors and re-run tlc-rs {audit_flag} {spec_arg}.")
        }
    };
    let tsv = render_audit_tsv(&payload, &how, elapsed_ms, audit_flag);
    let coach = render_audit_coach(&payload, &how, elapsed_ms);
    let json = render_audit_json(&payload, &how, elapsed_ms, audit_flag);

    let mut ux = options.llm_ux.clone();
    let json_stdout = matches!(ux.trace_json, Some(LlmTarget::Stdout));
    let mut io_ok = emit_subcmd_output(
        &ux,
        if json_stdout {
            ""
        } else {
            &payload.stdout_text
        },
        &payload.stderr_text,
        &tsv,
        &coach,
    );
    match ux.trace_json.take() {
        Some(LlmTarget::Stdout) => {
            for line in json.lines() {
                println!("{line}");
            }
        }
        Some(LlmTarget::File(path)) => {
            if let Err(err) = llm::write_atomic(&path, &json) {
                sink::eprintln(&format!(
                    "Error: cannot write --tlcrs-trace-json file: {err}"
                ));
                io_ok = false;
            }
        }
        Some(LlmTarget::Off) | None => {}
    }
    if !io_ok && payload.exit == 0 {
        1
    } else {
        payload.exit
    }
}

fn join_or_dash(items: &[String]) -> String {
    if items.is_empty() {
        "-".to_string()
    } else {
        items.join(",")
    }
}

fn render_audit_tsv(
    payload: &AuditPayload,
    how: &str,
    elapsed_ms: u128,
    audit_flag: &str,
) -> String {
    let mut tsv = String::new();
    let _ = writeln!(
        tsv,
        "WHAT\t{}\texit={}\tproof=no\tStatic pre-proof audit.",
        payload.verdict, payload.exit
    );
    let _ = writeln!(tsv, "WHY\t{}", clean_field(&payload.why));
    let _ = writeln!(
        tsv,
        "WHERE\tspec={}\tcfg={}\tstage=audit",
        clean_field(&payload.spec_display),
        clean_field(&payload.cfg_display)
    );
    let _ = writeln!(tsv, "WHEN\telapsed_ms={elapsed_ms}");
    let _ = writeln!(
        tsv,
        "WHO\tvars={}\tconsts={}\tinvariants={}\tproperties={}",
        clean_field(&join_or_dash(&payload.variables)),
        clean_field(&join_or_dash(&payload.constants)),
        clean_field(&join_or_dash(&payload.invariants)),
        clean_field(&join_or_dash(&payload.properties))
    );
    let _ = writeln!(
        tsv,
        "HOW_MUCH\tfindings={}\tvars={}\tconsts={}\tinvariants={}\tproperties={}",
        payload.findings.len(),
        payload.variables.len(),
        payload.constants.len(),
        payload.invariants.len(),
        payload.properties.len()
    );
    let _ = writeln!(tsv, "HOW\t{}", clean_field(how));
    let _ = writeln!(
        tsv,
        "ASSURANCE\ttier=syntactic_heuristic\tflags={audit_flag}\tbounds=proof=no"
    );
    for finding in &payload.findings {
        let _ = writeln!(
            tsv,
            "FINDING\t{}\t{}\t{}\t{}",
            finding.code.as_str(),
            clean_field(&finding.symbol),
            clean_field(&finding.detail),
            clean_field(&finding.remediation)
        );
    }
    tsv
}

fn render_audit_coach(payload: &AuditPayload, how: &str, elapsed_ms: u128) -> String {
    let badge = if payload.exit == 0 {
        "[OK]"
    } else {
        "[FIX REQUIRED]"
    };
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{badge} Static Pre-Proof Audit ({}, exit={}, {elapsed_ms} ms, proof=no)",
        payload.verdict, payload.exit
    );
    let _ = writeln!(out, "  Summary: {}", clean_field(&payload.why));
    for finding in &payload.findings {
        let _ = writeln!(
            out,
            "  - [{}] {}: {} (fix: {})",
            finding.code.as_str(),
            finding.symbol,
            finding.detail,
            finding.remediation
        );
    }
    let _ = writeln!(out, "  Next Step: {how}");
    out
}

fn render_audit_json(
    payload: &AuditPayload,
    how: &str,
    elapsed_ms: u128,
    audit_flag: &str,
) -> String {
    let mut findings_json = Vec::with_capacity(payload.findings.len());
    for f in &payload.findings {
        findings_json.push(format!(
            "{{\"code\":\"{}\",\"symbol\":\"{}\",\"detail\":\"{}\",\"remediation\":\"{}\"}}",
            json_escape(f.code.as_str()),
            json_escape(&f.symbol),
            json_escape(&f.detail),
            json_escape(&f.remediation)
        ));
    }
    format!(
        "{{\"schema\":\"tlcrs.trace.v1\",\"verdict\":\"{}\",\"exit\":{},\"proof\":false,\"stage\":\"audit\",\"assurance\":{{\"tier\":\"syntactic_heuristic\",\"flags\":[\"{}\"],\"bounds\":[\"proof=no\"]}},\"spec\":\"{}\",\"cfg\":\"{}\",\"why\":\"{}\",\"how\":\"{}\",\"finding_count\":{},\"findings\":[{}],\"metrics\":{{\"elapsed_ms\":{elapsed_ms},\"variables\":{},\"constants\":{},\"invariants\":{},\"properties\":{}}},\"total_steps\":0,\"steps\":[]}}\n",
        json_escape(payload.verdict),
        payload.exit,
        json_escape(audit_flag),
        json_escape(&payload.spec_display),
        json_escape(&payload.cfg_display),
        json_escape(&clean_field(&payload.why)),
        json_escape(&clean_field(how)),
        payload.findings.len(),
        findings_json.join(","),
        payload.variables.len(),
        payload.constants.len(),
        payload.invariants.len(),
        payload.properties.len()
    )
}
