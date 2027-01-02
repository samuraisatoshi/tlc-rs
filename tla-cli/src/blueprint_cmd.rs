use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use tla_sema::audit::parse_config;
use tla_sema::directives::{parse_directives_if_ext, Directive, SeamKind};
use tla_sema::history_soundness::check_directives_and_history;
use tla_sema::spec::{LoaderConfig, Spec, Verdict};

use crate::evidence_hash::{collect_semantic_flags, compute_evidence_hash, EvidenceInput};
use crate::options::RunOptions;
use crate::pcal_cmd::{self, resolve_tla_path};
use crate::request::standard_modules_location;
use crate::sany_cmd::deps::analyze_module;
use crate::sany_cmd::render::{
    absolute_parent, first_meaningful_error, resolve_cfg, CfgResolution,
};

#[path = "blueprint_render.rs"]
mod render;

pub(crate) use render::estimate_tokens;
use render::{
    render_blueprint_json, render_error_json, render_metrics_json, BlueprintAction, BlueprintData,
    BlueprintDomainTerm, BlueprintError, BlueprintMetrics, BlueprintMitigation, BlueprintVar,
    SCHEMA_BLUEPRINT, SCHEMA_METRICS,
};

pub fn run_blueprint(options: &RunOptions) -> i32 {
    let full = options.ext.blueprint_is_full();
    match extract_blueprint(options) {
        Ok(data) => {
            print!("{}", render_blueprint_json(&data, full));
            0
        }
        Err(err) => emit_error(SCHEMA_BLUEPRINT, &err),
    }
}

pub fn run_metrics(options: &RunOptions) -> i32 {
    match extract_blueprint(options) {
        Ok(data) => {
            print!("{}", render_metrics_json(&data));
            0
        }
        Err(err) => emit_error(SCHEMA_METRICS, &err),
    }
}

fn emit_error(schema: &str, err: &BlueprintError) -> i32 {
    print!("{}", render_error_json(schema, err));
    eprintln!("Error: {}", err.message);
    for detail in &err.details {
        eprintln!("  {detail}");
    }
    err.exit
}

pub(crate) fn extract_blueprint(options: &RunOptions) -> Result<BlueprintData, BlueprintError> {
    let tla_path = resolve_tla_path(&options.main_file);
    let root_name = tla_path.file_stem().map_or_else(
        || options.main_file.clone(),
        |s| s.to_string_lossy().into_owned(),
    );
    let spec_dir = absolute_parent(&tla_path);
    let ext_enabled = options.ext.ext.unwrap_or(true);

    if options.llm_ux.translate == Some(true) {
        pcal_cmd::translate_for_run(&options.main_file).map_err(|err| BlueprintError {
            code: "SYNTAX_OR_SEMA_ERROR",
            exit: 150,
            message: err,
            details: Vec::new(),
        })?;
    }

    if !tla_path.is_file() {
        return Err(BlueprintError {
            code: "SYNTAX_OR_SEMA_ERROR",
            exit: 150,
            message: format!("Cannot find TLA+ module file {}.", tla_path.display()),
            details: Vec::new(),
        });
    }

    let root_src = fs::read_to_string(&tla_path).map_err(|err| BlueprintError {
        code: "SYNTAX_OR_SEMA_ERROR",
        exit: 150,
        message: format!("Cannot read {}: {err}", tla_path.display()),
        details: Vec::new(),
    })?;

    let resolved_cfg = resolve_cfg(&tla_path, &root_name, options.config_file.as_deref());
    let (cfg_text, parsed_cfg) = match resolved_cfg {
        CfgResolution::MissingExplicit { display, .. } => {
            return Err(BlueprintError {
                code: "CONFIG_ERROR",
                exit: 151,
                message: format!("Configuration file not found: {display}."),
                details: Vec::new(),
            });
        }
        CfgResolution::Present { path, display } => {
            let text = fs::read_to_string(&path).map_err(|err| BlueprintError {
                code: "CONFIG_ERROR",
                exit: 151,
                message: format!("Cannot read {display}: {err}"),
                details: Vec::new(),
            })?;
            let cfg = parse_config(&text).map_err(|failure| BlueprintError {
                code: "CONFIG_ERROR",
                exit: 151,
                message: failure.message,
                details: Vec::new(),
            })?;
            (Some(text), Some(cfg))
        }
        CfgResolution::None => (None, None),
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
        return Err(BlueprintError {
            code: "SYNTAX_OR_SEMA_ERROR",
            exit: 150,
            message: detail,
            details: Vec::new(),
        });
    }

    let Some(root_mod) = spec.sema.modules.root else {
        drop(alone);
        return Err(BlueprintError {
            code: "SYNTAX_OR_SEMA_ERROR",
            exit: 150,
            message: format!("Missing root module {root_name}."),
            details: Vec::new(),
        });
    };

    let dir_res = parse_directives_if_ext(&root_src, ext_enabled);
    if ext_enabled && !dir_res.errors.is_empty() {
        let details: Vec<String> = dir_res
            .errors
            .iter()
            .map(|e| format!("line {}: [{}] {}", e.line, e.code, e.detail))
            .collect();
        drop(alone);
        return Err(BlueprintError {
            code: "DIRECTIVE_SYNTAX_ERROR",
            exit: 150,
            message: format!("Found {} invalid directive(s).", details.len()),
            details,
        });
    }

    let history_report = check_directives_and_history(
        &mut spec.sema,
        root_mod,
        parsed_cfg.as_ref(),
        &dir_res.directives,
    );
    if ext_enabled && !history_report.violations.is_empty() {
        let details: Vec<String> = history_report
            .violations
            .iter()
            .map(|v| format!("[{}] {}: {}", v.code, v.symbol, v.detail))
            .collect();
        drop(alone);
        return Err(BlueprintError {
            code: "HISTORY_SOUNDNESS_VIOLATION",
            exit: 150,
            message: format!("Found {} history or directive violation(s).", details.len()),
            details,
        });
    }

    let semantic_flags = collect_semantic_flags(options);
    let evidence = compute_evidence_hash(&EvidenceInput {
        spec: &spec,
        cfg_text: cfg_text.as_deref(),
        ext_enabled,
        release: crate::RELEASE,
        semantic_flags: &semantic_flags,
    })
    .map_err(|message| BlueprintError {
        code: "EVIDENCE_HASH_ERROR",
        exit: 150,
        message,
        details: Vec::new(),
    })?;

    let history_set: BTreeSet<String> = history_report.history_vars.iter().cloned().collect();
    let mut seam_map: BTreeMap<String, SeamKind> = BTreeMap::new();
    let mut mitigations_set: BTreeSet<(String, String)> = BTreeSet::new();
    let mut terms_set: BTreeSet<(String, String)> = BTreeSet::new();
    for dir in &dir_res.directives {
        match dir {
            Directive::Seam { kind, action, .. } => {
                seam_map.insert(action.clone(), *kind);
            }
            Directive::Mitigates {
                property, hazard, ..
            } => {
                mitigations_set.insert((property.clone(), hazard.clone()));
            }
            Directive::Domain {
                target, concept, ..
            } => {
                terms_set.insert((target.clone(), concept.clone()));
            }
            Directive::RoleHistory { .. } => {}
        }
    }

    let var_ids = spec.sema.variable_decls(root_mod);
    let mut var_names: Vec<String> = var_ids
        .iter()
        .map(|&vid| spec.sema.name(vid).to_string())
        .collect();
    var_names.sort();
    var_names.dedup();
    let variables: Vec<BlueprintVar> = var_names
        .iter()
        .map(|name| BlueprintVar {
            name: name.clone(),
            role: if history_set.contains(name) {
                "history"
            } else {
                "domain"
            },
        })
        .collect();

    let mut constants: Vec<String> = spec
        .sema
        .constant_decls(root_mod)
        .into_iter()
        .map(|cid| spec.sema.name(cid).to_string())
        .collect();
    constants.sort();
    constants.dedup();

    let mut invariants: Vec<String> = parsed_cfg
        .as_ref()
        .map(|c| c.invariants.clone())
        .unwrap_or_default();
    invariants.sort();
    invariants.dedup();

    let mut properties: Vec<String> = parsed_cfg
        .as_ref()
        .map(|c| c.properties.clone())
        .unwrap_or_default();
    properties.sort();
    properties.dedup();

    let op_ids = spec.sema.module_op_defs(root_mod);
    let deps = analyze_module(&spec.sema, &var_ids, &op_ids);
    drop(alone);

    let mut actions: Vec<BlueprintAction> = deps
        .actions
        .into_iter()
        .map(|act| {
            let write_set: BTreeSet<&str> = act.writes.iter().map(String::as_str).collect();
            let unchanged: Vec<String> = var_names
                .iter()
                .filter(|v| !write_set.contains(v.as_str()))
                .cloned()
                .collect();
            let seam = seam_map.get(&act.name).map(|k| k.as_str());
            BlueprintAction {
                name: act.name,
                reads: act.reads,
                writes: act.writes,
                unchanged,
                seam,
            }
        })
        .collect();
    actions.sort_by(|a, b| a.name.cmp(&b.name));

    let mut independent_pairs: Vec<(String, String)> = deps
        .independent_pairs
        .into_iter()
        .map(|(a, b)| if a <= b { (a, b) } else { (b, a) })
        .collect();
    independent_pairs.sort();
    independent_pairs.dedup();

    let mitigations: Vec<BlueprintMitigation> = mitigations_set
        .into_iter()
        .map(|(property, hazard)| BlueprintMitigation {
            property,
            hazard,
            status: "UNVERIFIED_STATIC",
        })
        .collect();
    let domain_glossary: Vec<BlueprintDomainTerm> = terms_set
        .into_iter()
        .map(|(target, concept)| BlueprintDomainTerm { target, concept })
        .collect();

    let fault_seams = seam_map.values().filter(|&&k| k == SeamKind::Fault).count();
    let command_seams = seam_map
        .values()
        .filter(|&&k| k == SeamKind::Command)
        .count();
    let metrics = BlueprintMetrics {
        vars: variables.len(),
        consts: constants.len(),
        actions: actions.len(),
        invariants: invariants.len(),
        properties: properties.len(),
        history_vars: history_set.len(),
        fault_seams,
        command_seams,
        independent_pairs: independent_pairs.len(),
        directives_ok: true,
        history_sound: true,
    };

    Ok(BlueprintData {
        module: root_name,
        evidence_hash: evidence.hash,
        modules: evidence.module_names,
        variables,
        constants,
        invariants,
        properties,
        actions,
        independent_pairs,
        mitigations,
        domain_glossary,
        metrics,
    })
}
