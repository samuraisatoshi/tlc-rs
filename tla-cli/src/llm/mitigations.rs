use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use tla_sema::audit::parse_config;
use tla_sema::directives::{parse_directives_if_ext, Directive};

use super::parse::Digest;

pub fn spec_has_mitigates(tla_path: &Path) -> bool {
    let Ok(source) = fs::read_to_string(tla_path) else {
        return false;
    };
    if !source.contains("@mitigates") {
        return false;
    }
    parse_directives_if_ext(&source, true)
        .directives
        .iter()
        .any(|d| matches!(d, Directive::Mitigates { .. }))
}

pub fn verified_mitigations_for_run(
    tla_path: &Path,
    cfg_path: Option<&Path>,
    ext_enabled: bool,
    digest: &Digest,
    vacuity_checked: bool,
    vacuity_count: usize,
) -> Vec<(String, String)> {
    if !ext_enabled
        || digest.what_code != "VALID_EXHAUSTIVE"
        || !digest.proof
        || digest.exit != 0
        || digest.queue != 0
        || !digest.dead_actions.is_empty()
        || !vacuity_checked
        || vacuity_count != 0
    {
        return Vec::new();
    }
    let Some(cfg_path) = cfg_path else {
        return Vec::new();
    };
    let Ok(cfg_text) = fs::read_to_string(cfg_path) else {
        return Vec::new();
    };
    let Ok(cfg) = parse_config(&cfg_text) else {
        return Vec::new();
    };
    if !cfg.constraints.is_empty() || !cfg.action_constraints.is_empty() {
        return Vec::new();
    }
    let Ok(source) = fs::read_to_string(tla_path) else {
        return Vec::new();
    };
    if !source.contains("@mitigates") {
        return Vec::new();
    }
    let parsed = parse_directives_if_ext(&source, true);
    if !parsed.errors.is_empty() {
        return Vec::new();
    }
    let mut out = BTreeSet::new();
    for dir in parsed.directives {
        if let Directive::Mitigates {
            property, hazard, ..
        } = dir
        {
            let checked = cfg.invariants.iter().any(|x| x == &property)
                || cfg.properties.iter().any(|x| x == &property);
            if checked {
                out.insert((property, hazard));
            }
        }
    }
    out.into_iter().collect()
}
