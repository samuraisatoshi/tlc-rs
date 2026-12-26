use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::ontology_lean::render_lean4;
use crate::ontology_port::{
    OntExport, OntGap, OntLeanExport, OntTriple, OntologyExporterPort, SpecOntologyGraph,
    CLASS_ABSTRACT_SPEC, CLASS_SPEC, PRED_CHECKS_VAR, PRED_HAS_INVARIANT, PRED_HAS_PROPERTY,
    PRED_HAS_VARIABLE, PRED_REFINES, RDF_TYPE,
};

pub struct CoreOntologyExporter;

impl OntologyExporterPort for CoreOntologyExporter {
    fn export_turtle(&self, triples: &[OntTriple]) -> Result<OntExport, String> {
        let unique = dedup_triples_in_order(triples);
        let mut body = String::new();
        for item in &unique {
            validate_iri(&item.subject)?;
            validate_iri(&item.predicate)?;
            validate_iri(&item.object)?;
            let _ = writeln!(
                body,
                "<{}> <{}> <{}> .",
                item.subject, item.predicate, item.object
            );
        }
        let gaps = self.find_gaps(&unique);
        Ok(OntExport {
            format: "turtle".to_string(),
            body,
            triple_count: unique.len(),
            gaps,
        })
    }

    fn find_gaps(&self, triples: &[OntTriple]) -> Vec<OntGap> {
        find_gaps_from_triples(triples)
    }

    fn export_lean4(&self, graph: &SpecOntologyGraph) -> Result<OntLeanExport, String> {
        Ok(render_lean4(graph))
    }
}

pub fn dedup_triples_in_order(triples: &[OntTriple]) -> Vec<OntTriple> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::with_capacity(triples.len());
    for item in triples {
        if seen.insert(item) {
            out.push(item.clone());
        }
    }
    out
}

pub fn find_gaps_from_triples(triples: &[OntTriple]) -> Vec<OntGap> {
    let mut specs = BTreeSet::new();
    let mut declared_specs = BTreeSet::new();
    let mut with_inv = BTreeSet::new();
    let mut with_refines = BTreeSet::new();
    let mut self_refines = BTreeSet::new();
    let mut refines_edges = Vec::new();
    let mut spec_vars = Vec::new();
    let mut spec_checkers: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut checker_vars: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();

    for item in triples {
        let s = item.subject.as_str();
        let o = item.object.as_str();
        if item.predicate == RDF_TYPE {
            if o == CLASS_SPEC {
                specs.insert(s);
                declared_specs.insert(s);
            } else if o == CLASS_ABSTRACT_SPEC {
                declared_specs.insert(s);
            }
        } else if item.predicate == PRED_HAS_INVARIANT {
            with_inv.insert(s);
            spec_checkers.entry(s).or_default().insert(o);
        } else if item.predicate == PRED_HAS_PROPERTY {
            spec_checkers.entry(s).or_default().insert(o);
        } else if item.predicate == PRED_REFINES {
            if s == o {
                self_refines.insert(s);
            } else {
                with_refines.insert(s);
                refines_edges.push((s, o));
            }
        } else if item.predicate == PRED_HAS_VARIABLE {
            spec_vars.push((s, o));
        } else if item.predicate == PRED_CHECKS_VAR {
            checker_vars.entry(s).or_default().insert(o);
        }
    }

    let mut gaps = Vec::new();
    for spec in &specs {
        if !with_inv.contains(spec) {
            gaps.push(OntGap {
                code: "MISSING_INVARIANT_EDGE".to_string(),
                entity: (*spec).to_string(),
                detail: "spec has no hasInvariant triple".to_string(),
            });
        }
        if self_refines.contains(spec) {
            gaps.push(OntGap {
                code: "SELF_REFINEMENT".to_string(),
                entity: (*spec).to_string(),
                detail: "spec refines itself".to_string(),
            });
        }
        if !with_refines.contains(spec) {
            gaps.push(OntGap {
                code: "MISSING_REFINEMENT_EDGE".to_string(),
                entity: (*spec).to_string(),
                detail: "spec has no refines triple".to_string(),
            });
        }
    }

    let mut dangling: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (source, target) in refines_edges {
        if specs.contains(source) && !declared_specs.contains(target) {
            dangling.entry(target).or_default().insert(source);
        }
    }
    for (target, sources) in dangling {
        let source_list: Vec<&str> = sources.into_iter().collect();
        gaps.push(OntGap {
            code: "DANGLING_REFINEMENT_TARGET".to_string(),
            entity: target.to_string(),
            detail: format!(
                "refines target referenced by {} lacks Spec or AbstractSpec rdf:type",
                source_list.join(", ")
            ),
        });
    }

    let mut spec_checked_vars: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (spec, checkers) in &spec_checkers {
        if !specs.contains(spec) {
            continue;
        }
        let target_vars = spec_checked_vars.entry(*spec).or_default();
        for checker in checkers {
            if let Some(vars) = checker_vars.get(checker) {
                target_vars.extend(vars.iter().copied());
            }
        }
    }

    for (spec, var) in spec_vars {
        if specs.contains(spec)
            && !spec_checked_vars
                .get(spec)
                .is_some_and(|vars| vars.contains(var))
        {
            gaps.push(OntGap {
                code: "DISCONNECTED_VARIABLE".to_string(),
                entity: var.to_string(),
                detail: format!(
                    "variable of {spec} is not referenced by any checksVariable triple"
                ),
            });
        }
    }

    gaps.sort_by(|a, b| (&a.entity, &a.code, &a.detail).cmp(&(&b.entity, &b.code, &b.detail)));
    gaps.dedup_by(|a, b| a.entity == b.entity && a.code == b.code);
    gaps
}

pub fn validate_iri(iri: &str) -> Result<(), String> {
    if iri.starts_with("_:") {
        return Err(format!("blank node is not allowed as IRI: {iri}"));
    }
    let rest = iri
        .strip_prefix("https://")
        .or_else(|| iri.strip_prefix("http://"))
        .ok_or_else(|| format!("IRI must use http or https scheme: {iri}"))?;
    if rest.is_empty() {
        return Err(format!("IRI is missing authority and path: {iri}"));
    }
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.is_empty() {
        return Err(format!("IRI has empty authority: {iri}"));
    }
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, hp)| hp);
    if host_port.is_empty() {
        return Err(format!("IRI has empty host: {iri}"));
    }
    if host_port.starts_with('[') {
        let Some(close) = host_port.find(']') else {
            return Err(format!("IRI has unclosed IPv6 literal: {iri}"));
        };
        let tail = &host_port[close + 1..];
        if !tail.is_empty() {
            let port = tail
                .strip_prefix(':')
                .ok_or_else(|| format!("IRI has invalid host suffix: {iri}"))?;
            if !port.bytes().all(|b| b.is_ascii_digit()) {
                return Err(format!("IRI has invalid port: {iri}"));
            }
        }
    } else if let Some((host, port)) = host_port.rsplit_once(':') {
        if host.is_empty() || host.contains(':') || !port.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("IRI has invalid host or port: {iri}"));
        }
    }

    let suffix = &rest[authority_end..];
    if suffix.contains('[') || suffix.contains(']') {
        return Err(format!(
            "IRI contains unencoded bracket in path/query: {iri}"
        ));
    }
    if suffix.matches('#').count() > 1 {
        return Err(format!("IRI contains multiple fragment separators: {iri}"));
    }

    let bytes = iri.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len()
                || !bytes[i + 1].is_ascii_hexdigit()
                || !bytes[i + 2].is_ascii_hexdigit()
            {
                return Err(format!("IRI contains invalid percent-encoding: {iri}"));
            }
            i += 3;
            continue;
        }
        i += 1;
    }

    for ch in iri.chars() {
        let code = ch as u32;
        let is_bidi = (0x202A..=0x202E).contains(&code)
            || (0x2066..=0x2069).contains(&code)
            || matches!(code, 0x200E | 0x200F | 0x061C);
        let is_pua = (0xE000..=0xF8FF).contains(&code)
            || (0xF0000..=0xFFFFD).contains(&code)
            || (0x100000..=0x10FFFD).contains(&code);
        let is_nonchar = (0xFDD0..=0xFDEF).contains(&code) || (code & 0xFFFE) == 0xFFFE;
        if ch.is_control()
            || ch.is_whitespace()
            || code <= 0x20
            || code == 0x7F
            || is_bidi
            || is_pua
            || is_nonchar
            || matches!(ch, '<' | '>' | '"' | '{' | '}' | '|' | '^' | '`' | '\\')
        {
            return Err(format!("IRI contains invalid character: {iri}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn triple(subject: &str, predicate: &str, object: &str) -> OntTriple {
        OntTriple {
            subject: subject.to_string(),
            predicate: predicate.to_string(),
            object: object.to_string(),
        }
    }

    #[test]
    fn untyped_spec_uri_produces_no_false_gaps() {
        let triples = vec![triple(
            "https://tlc-rs.local/spec/Untyped",
            PRED_HAS_INVARIANT,
            "https://tlc-rs.local/inv/TypeOK",
        )];
        assert!(find_gaps_from_triples(&triples).is_empty());
    }

    #[test]
    fn untyped_checker_does_not_suppress_disconnected_variable() {
        let triples = vec![
            triple("https://tlc-rs.local/spec/A", RDF_TYPE, CLASS_SPEC),
            triple(
                "https://tlc-rs.local/spec/A",
                PRED_HAS_VARIABLE,
                "https://tlc-rs.local/var/A/x",
            ),
            triple(
                "https://tlc-rs.local/inv/Unrelated",
                PRED_CHECKS_VAR,
                "https://tlc-rs.local/var/A/x",
            ),
        ];
        let gaps = find_gaps_from_triples(&triples);
        assert!(gaps
            .iter()
            .any(|g| g.code == "DISCONNECTED_VARIABLE" && g.entity.ends_with("/x")));
    }

    #[test]
    fn self_refinement_and_shared_dangling_target_are_reported() {
        let triples = vec![
            triple("https://tlc-rs.local/spec/A", RDF_TYPE, CLASS_SPEC),
            triple(
                "https://tlc-rs.local/spec/A",
                PRED_REFINES,
                "https://tlc-rs.local/spec/A",
            ),
            triple("https://tlc-rs.local/spec/B", RDF_TYPE, CLASS_SPEC),
            triple(
                "https://tlc-rs.local/spec/B",
                PRED_REFINES,
                "https://tlc-rs.local/spec/Ghost",
            ),
            triple("https://tlc-rs.local/spec/C", RDF_TYPE, CLASS_SPEC),
            triple(
                "https://tlc-rs.local/spec/C",
                PRED_REFINES,
                "https://tlc-rs.local/spec/Ghost",
            ),
            triple(
                "https://tlc-rs.local/spec/UntypedSrc",
                PRED_REFINES,
                "https://tlc-rs.local/spec/IgnoredGhost",
            ),
        ];
        let gaps = find_gaps_from_triples(&triples);
        assert!(gaps
            .iter()
            .any(|g| g.code == "SELF_REFINEMENT" && g.entity.ends_with("/A")));
        assert!(gaps
            .iter()
            .any(|g| g.code == "MISSING_REFINEMENT_EDGE" && g.entity.ends_with("/A")));
        let dangling = gaps
            .iter()
            .find(|g| g.code == "DANGLING_REFINEMENT_TARGET")
            .unwrap();
        assert!(dangling.detail.contains("/spec/B"));
        assert!(dangling.detail.contains("/spec/C"));
        assert!(!gaps.iter().any(|g| g.entity.ends_with("/IgnoredGhost")));
    }

    #[test]
    fn core_exporter_deduplicates_triples_and_validates_iris_strictly() {
        let item = triple(
            "https://tlc-rs.local/spec/Módulo",
            PRED_HAS_INVARIANT,
            "https://tlc-rs.local/inv/TypeOK",
        );
        let export = CoreOntologyExporter
            .export_turtle(&[item.clone(), item])
            .unwrap();
        assert_eq!(export.triple_count, 1);

        assert!(validate_iri("https://tlc-rs.local/spec/Módulo").is_ok());
        assert!(validate_iri("https://[::1]:8080/spec/A").is_ok());
        assert!(validate_iri("https://tlc-rs.local/spec/Bad Space").is_err());
        assert!(validate_iri("https://tlc-rs.local/spec/%ZZ").is_err());
        assert!(validate_iri("https://tlc-rs.local/spec/trail%").is_err());
        assert!(validate_iri("https://tlc-rs.local/spec/[bad]").is_err());
        assert!(validate_iri("https://tlc-rs.local/spec/a#b#c").is_err());
        assert!(validate_iri("https:///path").is_err());
        assert!(validate_iri("https://host:abc/path").is_err());
        assert!(validate_iri("https://tlc-rs.local/spec/\u{202E}rtl").is_err());
        assert!(validate_iri("https://tlc-rs.local/spec/\u{E000}").is_err());
        assert!(validate_iri("https://tlc-rs.local/spec/\u{FDD0}").is_err());
        assert!(validate_iri("relative/path").is_err());
        assert!(validate_iri("_:b0").is_err());
    }
}
