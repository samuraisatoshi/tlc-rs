use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;

use tla_check::{Outcome, VacuityMode};
use tla_sema::audit::parse_config;
use tla_sema::directives::{parse_directives_if_ext, Directive};
use tla_sema::history_soundness::check_directives_and_history;
use tla_sema::ontology_extract::extract_spec_ontology;
use tla_sema::spec::{LoaderConfig, Source, Spec, Verdict};

use crate::evidence_hash::{collect_semantic_flags, compute_evidence_hash, EvidenceInput};
use crate::llm::json::json_escape;
use crate::options::RunOptions;
use crate::pcal_cmd::{self, resolve_tla_path};
use crate::request::{request_of, standard_modules_location};
use crate::sany_cmd::render::{
    absolute_parent, first_meaningful_error, resolve_cfg, CfgResolution,
};

pub const EXIT_REFINEMENT_FAILED: i32 = 9;
pub const SCHEMA_REFINEMENT: &str = "tlcrs.refinement.v1";

struct DomainDrift {
    kind: &'static str,
    source_module: String,
    concept: String,
    detail: String,
}

struct MitigationResult {
    property: String,
    hazard: String,
    status: &'static str,
    reason: &'static str,
}

struct QuietGuard;

impl QuietGuard {
    fn enter() -> Self {
        tla_msg::sink::set_quiet(true);
        Self
    }
}

impl Drop for QuietGuard {
    fn drop(&mut self) {
        tla_msg::sink::set_quiet(false);
    }
}

pub fn run_check_refinement(options: &RunOptions) -> i32 {
    let tla_path = resolve_tla_path(&options.main_file);
    let root_name = tla_path.file_stem().map_or_else(
        || options.main_file.clone(),
        |s| s.to_string_lossy().into_owned(),
    );
    let spec_dir = absolute_parent(&tla_path);
    let ext_enabled = options.ext.ext.unwrap_or(true);

    if options.llm_ux.translate == Some(true) {
        if let Err(err) = pcal_cmd::translate_for_run(&options.main_file) {
            return emit_err("SYNTAX_OR_SEMA_ERROR", 150, &err);
        }
    }

    if !tla_path.is_file() {
        return emit_err(
            "SYNTAX_OR_SEMA_ERROR",
            150,
            &format!("Cannot find TLA+ module file {}.", tla_path.display()),
        );
    }

    let root_src = match fs::read_to_string(&tla_path) {
        Ok(text) => text,
        Err(err) => {
            return emit_err(
                "SYNTAX_OR_SEMA_ERROR",
                150,
                &format!("Cannot read {}: {err}", tla_path.display()),
            );
        }
    };

    let (cfg_text, parsed_cfg) =
        match resolve_cfg(&tla_path, &root_name, options.config_file.as_deref()) {
            CfgResolution::MissingExplicit { display, .. } => {
                return emit_err(
                    "CONFIG_ERROR",
                    151,
                    &format!("Configuration file not found: {display}."),
                );
            }
            CfgResolution::Present { path, display } => {
                let text = match fs::read_to_string(&path) {
                    Ok(t) => t,
                    Err(err) => {
                        return emit_err(
                            "CONFIG_ERROR",
                            151,
                            &format!("Cannot read {display}: {err}"),
                        );
                    }
                };
                match parse_config(&text) {
                    Ok(cfg) => (text, cfg),
                    Err(failure) => return emit_err("CONFIG_ERROR", 151, &failure.message),
                }
            }
            CfgResolution::None => {
                return emit_err(
                "CONFIG_ERROR",
                151,
                "--tlcrs-check-refinement requires a .cfg file with SPECIFICATION or INIT/NEXT.",
            );
            }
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
        drop(alone);
        return emit_err("SYNTAX_OR_SEMA_ERROR", 150, &detail);
    }

    let Some(root_mod) = spec.sema.modules.root else {
        drop(alone);
        return emit_err(
            "SYNTAX_OR_SEMA_ERROR",
            150,
            &format!("Missing root module {root_name}."),
        );
    };

    let dir_res = parse_directives_if_ext(&root_src, ext_enabled);
    if ext_enabled && !dir_res.errors.is_empty() {
        let mut msg = String::from("Native directive error:");
        for err in &dir_res.errors {
            let _ = write!(msg, " line {} [{}] {};", err.line, err.code, err.detail);
        }
        drop(alone);
        return emit_err("DIRECTIVE_SYNTAX_ERROR", 150, &msg);
    }

    let history_report = check_directives_and_history(
        &mut spec.sema,
        root_mod,
        Some(&parsed_cfg),
        &dir_res.directives,
    );
    if ext_enabled && !history_report.violations.is_empty() {
        let mut msg = String::from("Directive or history soundness violation:");
        for v in &history_report.violations {
            let _ = write!(msg, " [{}] {}: {};", v.code, v.symbol, v.detail);
        }
        drop(alone);
        return emit_err("HISTORY_SOUNDNESS_VIOLATION", 150, &msg);
    }

    let semantic_flags = collect_semantic_flags(options);
    let evidence_hash = match compute_evidence_hash(&EvidenceInput {
        spec: &spec,
        cfg_text: Some(&cfg_text),
        ext_enabled,
        release: crate::RELEASE,
        semantic_flags: &semantic_flags,
    }) {
        Ok(digest) => digest.hash,
        Err(err) => {
            drop(alone);
            return emit_err("EVIDENCE_HASH_ERROR", 150, &err);
        }
    };

    let graph = extract_spec_ontology(&mut spec.sema, root_mod, Some(&parsed_cfg));
    let mut abs_set = BTreeSet::new();
    for edge in &graph.refinements {
        abs_set.insert(edge.abstract_spec.clone());
    }
    let abstract_specs: Vec<String> = abs_set.into_iter().collect();
    let domain_drift = if ext_enabled {
        detect_domain_drift(&spec, &root_name, &dir_res.directives)
    } else {
        Vec::new()
    };
    drop(alone);

    if abstract_specs.is_empty() && parsed_cfg.properties.is_empty() {
        let json = render_refinement_json(
            "REFINEMENT_FAILED",
            EXIT_REFINEMENT_FAILED,
            false,
            false,
            &root_name,
            &evidence_hash,
            &abstract_specs,
            false,
            0,
            false,
            &[],
            &domain_drift,
            "No INSTANCE refinement or temporal PROPERTY declared in specification.",
        );
        print!("{json}");
        return EXIT_REFINEMENT_FAILED;
    }

    let has_constraints =
        !parsed_cfg.constraints.is_empty() || !parsed_cfg.action_constraints.is_empty();
    let is_bounded = options.simulate || options.dfid.is_some() || options.recover.is_some();
    let mut req = request_of(
        options,
        options.fp_index.unwrap_or(0),
        options.seed.unwrap_or(0),
        None,
        None,
    );
    req.options.ext.ext = ext_enabled;
    req.options.ext.check_machine_closure = true;
    req.options.ext.vacuity = VacuityMode::Warn;
    req.options.warnings = false;

    let quiet = QuietGuard::enter();
    let outcome = tla_check::process(&req);
    drop(quiet);

    let mc_ok = matches!(outcome, Outcome::Finished(tla_msg::ec::NO_ERROR));
    let vacuity_checked = tla_check::last_vacuity_checked();
    let vacuity_count = tla_check::last_vacuity_count();
    let refinement_ok = mc_ok && !is_bounded;
    let proof = refinement_ok && !has_constraints && vacuity_checked && vacuity_count == 0;

    let mitigations = evaluate_mitigations(
        &dir_res.directives,
        &parsed_cfg,
        refinement_ok,
        is_bounded,
        has_constraints,
        vacuity_checked,
        vacuity_count,
    );

    let (verdict, exit, why) = if !refinement_ok {
        let msg = if is_bounded {
            "Refinement check requires exhaustive BFS (not simulate, dfid, or recover)."
        } else {
            "Model checking failed to verify refinement obligations."
        };
        ("REFINEMENT_FAILED", EXIT_REFINEMENT_FAILED, msg)
    } else if vacuity_count > 0 {
        (
            "REFINEMENT_VACUOUS",
            crate::EXIT_AUDIT_WEAK,
            "Refinement passed with vacuous obligations.",
        )
    } else {
        (
            "REFINEMENT_OK",
            0,
            "Refinement check completed with zero errors and zero vacuity.",
        )
    };

    print!(
        "{}",
        render_refinement_json(
            verdict,
            exit,
            proof,
            refinement_ok,
            &root_name,
            &evidence_hash,
            &abstract_specs,
            vacuity_checked,
            vacuity_count,
            has_constraints,
            &mitigations,
            &domain_drift,
            why,
        )
    );
    exit
}

fn detect_domain_drift(
    spec: &Spec,
    root_name: &str,
    root_directives: &[Directive],
) -> Vec<DomainDrift> {
    let mut root_domains: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for dir in root_directives {
        if let Directive::Domain {
            target, concept, ..
        } = dir
        {
            root_domains
                .entry(concept.clone())
                .or_default()
                .insert(target.clone());
        }
    }

    let mut drifts = Vec::new();
    for unit in &spec.units {
        if unit.name == root_name {
            continue;
        }
        let raw = match &unit.source {
            Source::Standard(_) => continue,
            Source::File(path) => match fs::read_to_string(path) {
                Ok(text) => text,
                Err(_) => continue,
            },
            Source::Extracted(text) => text.as_ref().to_string(),
        };
        if !raw.contains("@domain") {
            continue;
        }
        let parsed = parse_directives_if_ext(&raw, true);
        let mut abs_domains: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for dir in parsed.directives {
            if let Directive::Domain {
                target, concept, ..
            } = dir
            {
                abs_domains.entry(concept).or_default().insert(target);
            }
        }
        for (concept, abs_targets) in abs_domains {
            match root_domains.get(&concept) {
                None => drifts.push(DomainDrift {
                    kind: "dropped_concept",
                    source_module: unit.name.clone(),
                    concept: concept.clone(),
                    detail: format!(
                        "domain concept '{concept}' from {} is missing in {root_name}",
                        unit.name
                    ),
                }),
                Some(impl_targets) if abs_targets.len() == 1 && impl_targets.len() > 1 => {
                    drifts.push(DomainDrift {
                        kind: "split_concept",
                        source_module: unit.name.clone(),
                        concept: concept.clone(),
                        detail: format!(
                            "domain concept '{concept}' from {} is split across {} targets in {root_name}",
                            unit.name,
                            impl_targets.len()
                        ),
                    });
                }
                Some(_) => {}
            }
        }
    }
    drifts
}

fn evaluate_mitigations(
    directives: &[Directive],
    cfg: &tla_sema::audit::ModelConfig,
    refinement_ok: bool,
    is_bounded: bool,
    has_constraints: bool,
    vacuity_checked: bool,
    vacuity_count: usize,
) -> Vec<MitigationResult> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for dir in directives {
        if let Directive::Mitigates {
            property, hazard, ..
        } = dir
        {
            if !seen.insert((property.clone(), hazard.clone())) {
                continue;
            }
            let in_cfg = cfg.invariants.iter().any(|x| x == property)
                || cfg.properties.iter().any(|x| x == property);
            let (status, reason) = if !refinement_ok {
                ("MITIGATION_UNVERIFIED", "refinement_failed")
            } else if is_bounded {
                ("MITIGATION_UNVERIFIED", "bounded_run")
            } else if has_constraints {
                ("MITIGATION_UNVERIFIED", "constraints_active")
            } else if !vacuity_checked {
                ("MITIGATION_UNVERIFIED", "vacuity_unchecked")
            } else if vacuity_count > 0 {
                ("MITIGATION_UNVERIFIED", "vacuity_detected")
            } else if !in_cfg {
                ("MITIGATION_UNVERIFIED", "property_not_in_cfg")
            } else {
                ("MITIGATION_VERIFIED", "verified")
            };
            out.push(MitigationResult {
                property: property.clone(),
                hazard: hazard.clone(),
                status,
                reason,
            });
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn render_refinement_json(
    verdict: &str,
    exit: i32,
    proof: bool,
    refinement_ok: bool,
    module: &str,
    evidence_hash: &str,
    abstract_specs: &[String],
    vacuity_checked: bool,
    vacuity_count: usize,
    has_constraints: bool,
    mitigations: &[MitigationResult],
    domain_drift: &[DomainDrift],
    why: &str,
) -> String {
    let mut out = String::with_capacity(512);
    let _ = write!(
        out,
        "{{\"schema\":\"{SCHEMA_REFINEMENT}\",\"verdict\":\"{}\",\"exit\":{exit},\"proof\":{proof},\"refinement_ok\":{refinement_ok},\"module\":\"{}\",\"evidence_hash\":\"{}\",\"vacuity_checked\":{vacuity_checked},\"vacuity_count\":{vacuity_count},\"constraints_active\":{has_constraints},\"why\":\"{}\",\"abstract_specs\":[",
        json_escape(verdict),
        json_escape(module),
        json_escape(evidence_hash),
        json_escape(why)
    );
    for (i, a) in abstract_specs.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "\"{}\"", json_escape(a));
    }
    out.push_str("],\"mitigations\":[");
    for (i, m) in mitigations.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"property\":\"{}\",\"hazard\":\"{}\",\"status\":\"{}\",\"reason\":\"{}\"}}",
            json_escape(&m.property),
            json_escape(&m.hazard),
            m.status,
            m.reason
        );
    }
    out.push_str("],\"domain_drift\":[");
    for (i, d) in domain_drift.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"code\":\"ONTOLOGY_DOMAIN_DRIFT\",\"kind\":\"{}\",\"source_module\":\"{}\",\"concept\":\"{}\",\"detail\":\"{}\"}}",
            d.kind,
            json_escape(&d.source_module),
            json_escape(&d.concept),
            json_escape(&d.detail)
        );
    }
    let _ = writeln!(out, "]}}");
    out
}

fn emit_err(code: &str, exit: i32, message: &str) -> i32 {
    println!(
        "{{\"schema\":\"{SCHEMA_REFINEMENT}\",\"verdict\":\"{}\",\"exit\":{exit},\"proof\":false,\"refinement_ok\":false,\"error\":\"{}\"}}",
        json_escape(code),
        json_escape(message)
    );
    eprintln!("Error: {message}");
    exit
}
