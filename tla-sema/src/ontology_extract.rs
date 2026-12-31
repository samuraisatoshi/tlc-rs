use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::ast::ACTION_LEVEL;
use crate::audit_walk::{Auditor, ScanAcc};
use crate::graph::{Data, Nid};
use crate::ontology_port::{
    BlastRadiusEntry, OntTriple, RefinementEdge, SpecOntologyGraph, CLASS_ABSTRACT_SPEC,
    CLASS_ACTION, CLASS_CONSTANT, CLASS_INVARIANT, CLASS_PROPERTY, CLASS_SPEC, CLASS_VARIABLE,
    PRED_CHECKS_VAR, PRED_EXTENDS, PRED_HAS_ACTION, PRED_HAS_CONSTANT, PRED_HAS_INVARIANT,
    PRED_HAS_PROPERTY, PRED_HAS_VARIABLE, PRED_MAPS_SYMBOL, PRED_REFINES, PRED_TOUCHES_VAR,
    RDF_TYPE,
};
use crate::sema::Sema;
use tla_syntax::config::ModelConfig;

const BASE_IRI: &str = "https://tlc-rs.local";

#[derive(Default)]
struct BlastSets {
    invariants: BTreeSet<String>,
    properties: BTreeSet<String>,
    actions: BTreeSet<String>,
}

struct RawInstance {
    abstract_spec: String,
    alias: Option<String>,
    module_id: Nid,
    mapped_symbols: Vec<String>,
    subst_exprs: Vec<Nid>,
    subst_pairs: Vec<(String, Nid)>,
}

pub fn extract_spec_ontology(
    sema: &mut Sema,
    root_mod: Nid,
    config: Option<&ModelConfig>,
) -> SpecOntologyGraph {
    let module_name = sema.module(root_mod).name.to_string();
    let root_iri = spec_iri(&module_name);

    let extendees = collect_extendees(sema, root_mod);
    let instances = collect_instances(sema, root_mod);
    let action_defs = collect_action_defs(sema, root_mod);
    let raw_refs: Vec<crate::ontology_lean_types::RawRefinementInfo> = instances
        .iter()
        .map(|inst| {
            let abs_vars: Vec<(Nid, String)> = sema
                .variable_decls(inst.module_id)
                .into_iter()
                .map(|vid| (vid, sema.name(vid).to_string()))
                .collect();
            let mut abs_ops = BTreeMap::new();
            for oid in sema.module_op_defs(inst.module_id) {
                if let Data::OpDef(def) = &sema.node(oid).data {
                    abs_ops.entry(def.sym.name.to_string()).or_insert(oid);
                }
            }
            crate::ontology_lean_types::RawRefinementInfo {
                abstract_spec: inst.abstract_spec.clone(),
                alias: inst.alias.clone(),
                abs_vars,
                abs_ops,
                subst_pairs: inst.subst_pairs.clone(),
            }
        })
        .collect();

    let auditor = Auditor::new(sema, root_mod);
    let variables: Vec<String> = auditor.vars.values().cloned().collect();
    let constants: Vec<String> = auditor.consts.values().cloned().collect();
    let invariants = dedup_resolved(
        config.map(|c| c.invariants.as_slice()).unwrap_or(&[]),
        &auditor.ops_by_name,
    );
    let properties = dedup_resolved(
        config.map(|c| c.properties.as_slice()).unwrap_or(&[]),
        &auditor.ops_by_name,
    );
    let actions: Vec<String> = action_defs.iter().map(|(n, _)| n.clone()).collect();

    let mut triples = Vec::new();
    push_triple(&mut triples, &root_iri, RDF_TYPE, CLASS_SPEC);

    for var in &variables {
        let v_iri = scoped_iri("var", &module_name, var);
        push_triple(&mut triples, &root_iri, PRED_HAS_VARIABLE, &v_iri);
        push_triple(&mut triples, &v_iri, RDF_TYPE, CLASS_VARIABLE);
    }
    for c_name in &constants {
        let c_iri = scoped_iri("const", &module_name, c_name);
        push_triple(&mut triples, &root_iri, PRED_HAS_CONSTANT, &c_iri);
        push_triple(&mut triples, &c_iri, RDF_TYPE, CLASS_CONSTANT);
    }

    let mut blast_map: BTreeMap<String, BlastSets> = BTreeMap::new();
    for var in &variables {
        blast_map.entry(var.clone()).or_default();
    }
    for c_name in &constants {
        blast_map.entry(c_name.clone()).or_default();
    }

    for inv in &invariants {
        let i_iri = scoped_iri("inv", &module_name, inv);
        push_triple(&mut triples, &root_iri, PRED_HAS_INVARIANT, &i_iri);
        push_triple(&mut triples, &i_iri, RDF_TYPE, CLASS_INVARIANT);
        if let Some(&inv_id) = auditor.ops_by_name.get(inv) {
            record_checker_blast(
                &auditor,
                inv_id,
                inv,
                &module_name,
                &i_iri,
                true,
                &mut triples,
                &mut blast_map,
            );
        }
    }

    for prop in &properties {
        let p_iri = scoped_iri("prop", &module_name, prop);
        push_triple(&mut triples, &root_iri, PRED_HAS_PROPERTY, &p_iri);
        push_triple(&mut triples, &p_iri, RDF_TYPE, CLASS_PROPERTY);
        if let Some(&prop_id) = auditor.ops_by_name.get(prop) {
            record_checker_blast(
                &auditor,
                prop_id,
                prop,
                &module_name,
                &p_iri,
                false,
                &mut triples,
                &mut blast_map,
            );
        }
    }

    for (act_name, act_id) in &action_defs {
        let a_iri = scoped_iri("action", &module_name, act_name);
        push_triple(&mut triples, &root_iri, PRED_HAS_ACTION, &a_iri);
        push_triple(&mut triples, &a_iri, RDF_TYPE, CLASS_ACTION);
        let mut acc = ScanAcc::default();
        let mut active = BTreeSet::new();
        auditor.scan(*act_id, false, false, false, &mut active, &mut acc);
        for vid in acc.vars {
            if let Some(vname) = auditor.vars.get(&vid) {
                let v_iri = scoped_iri("var", &module_name, vname);
                push_triple(&mut triples, &a_iri, PRED_TOUCHES_VAR, &v_iri);
                blast_map
                    .entry(vname.clone())
                    .or_default()
                    .actions
                    .insert(act_name.clone());
            }
        }
        for cid in acc.all_consts {
            if let Some(cname) = auditor.consts.get(&cid) {
                blast_map
                    .entry(cname.clone())
                    .or_default()
                    .actions
                    .insert(act_name.clone());
            }
        }
    }

    for ext_name in &extendees {
        let e_iri = spec_iri(ext_name);
        push_triple(&mut triples, &root_iri, PRED_EXTENDS, &e_iri);
        push_triple(&mut triples, &e_iri, RDF_TYPE, CLASS_ABSTRACT_SPEC);
    }

    let mut refinements = Vec::with_capacity(instances.len());
    for (idx, raw) in instances.into_iter().enumerate() {
        let abs_iri = spec_iri(&raw.abstract_spec);
        let inst_label = match &raw.alias {
            Some(alias) if !alias.is_empty() => format!("{}_{}", raw.abstract_spec, alias),
            _ => format!("{}_{}", raw.abstract_spec, idx + 1),
        };
        let inst_iri = scoped_iri("inst", &module_name, &inst_label);
        push_triple(&mut triples, &root_iri, PRED_REFINES, &abs_iri);
        push_triple(&mut triples, &abs_iri, RDF_TYPE, CLASS_ABSTRACT_SPEC);
        for sym in &raw.mapped_symbols {
            let s_iri = scoped_iri("sym", &raw.abstract_spec, sym);
            push_triple(&mut triples, &inst_iri, PRED_MAPS_SYMBOL, &s_iri);
        }
        for expr in &raw.subst_exprs {
            let mut acc = ScanAcc::default();
            let mut active = BTreeSet::new();
            auditor.scan(*expr, false, false, false, &mut active, &mut acc);
            for vid in acc.vars {
                if let Some(vname) = auditor.vars.get(&vid) {
                    blast_map
                        .entry(vname.clone())
                        .or_default()
                        .actions
                        .insert(format!("refines:{inst_label}"));
                }
            }
            for cid in acc.all_consts {
                if let Some(cname) = auditor.consts.get(&cid) {
                    blast_map
                        .entry(cname.clone())
                        .or_default()
                        .actions
                        .insert(format!("refines:{inst_label}"));
                }
            }
        }
        refinements.push(RefinementEdge {
            impl_spec: module_name.clone(),
            abstract_spec: raw.abstract_spec,
            alias: raw.alias,
            mapped_symbols: raw.mapped_symbols,
        });
    }

    triples.sort();
    triples.dedup();

    let blast_radius = blast_map
        .into_iter()
        .map(|(symbol, sets)| BlastRadiusEntry {
            symbol,
            affected_invariants: sets.invariants.into_iter().collect(),
            affected_properties: sets.properties.into_iter().collect(),
            affected_actions: sets.actions.into_iter().collect(),
        })
        .collect();

    let lean_semantics = crate::ontology_lean_extract::extract_lean_semantics(
        auditor.sema,
        root_mod,
        config,
        &auditor,
        &invariants,
        &raw_refs,
    );

    SpecOntologyGraph {
        module_name,
        variables,
        constants,
        invariants,
        properties,
        actions,
        extendees,
        refinements,
        blast_radius,
        triples,
        lean_semantics: Some(lean_semantics),
    }
}

#[allow(clippy::too_many_arguments)]
fn record_checker_blast(
    auditor: &Auditor<'_>,
    op_id: Nid,
    op_name: &str,
    module_name: &str,
    checker_iri: &str,
    is_invariant: bool,
    triples: &mut Vec<OntTriple>,
    blast_map: &mut BTreeMap<String, BlastSets>,
) {
    let mut acc = ScanAcc::default();
    let mut active = BTreeSet::new();
    auditor.scan(op_id, false, false, false, &mut active, &mut acc);
    for vid in acc.vars {
        if let Some(vname) = auditor.vars.get(&vid) {
            let v_iri = scoped_iri("var", module_name, vname);
            push_triple(triples, checker_iri, PRED_CHECKS_VAR, &v_iri);
            let entry = blast_map.entry(vname.clone()).or_default();
            if is_invariant {
                entry.invariants.insert(op_name.to_string());
            } else {
                entry.properties.insert(op_name.to_string());
            }
        }
    }
    for cid in acc.all_consts {
        if let Some(cname) = auditor.consts.get(&cid) {
            let entry = blast_map.entry(cname.clone()).or_default();
            if is_invariant {
                entry.invariants.insert(op_name.to_string());
            } else {
                entry.properties.insert(op_name.to_string());
            }
        }
    }
}

fn dedup_resolved(names: &[String], ops_by_name: &BTreeMap<String, Nid>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for name in names {
        if ops_by_name.contains_key(name) && seen.insert(name.clone()) {
            out.push(name.clone());
        }
    }
    out
}

fn collect_extendees(sema: &Sema, root_mod: Nid) -> Vec<String> {
    let mut out = BTreeSet::new();
    for &ext_id in &sema.module(root_mod).extendees {
        if ext_id.is_null() {
            continue;
        }
        if let Data::Module(m) = &sema.node(ext_id).data {
            if !m.is_standard {
                out.insert(m.name.to_string());
            }
        }
    }
    out.into_iter().collect()
}

fn collect_instances(sema: &mut Sema, root_mod: Nid) -> Vec<RawInstance> {
    let mut seen_mods = BTreeSet::new();
    let mut seen_nodes = BTreeSet::new();
    let mut out = Vec::new();
    collect_instances_in_module(sema, root_mod, &mut seen_mods, &mut seen_nodes, &mut out);
    out.sort_by(|a, b| (&a.abstract_spec, &a.alias).cmp(&(&b.abstract_spec, &b.alias)));
    out
}

fn collect_instances_in_module(
    sema: &mut Sema,
    mod_id: Nid,
    seen_mods: &mut BTreeSet<Nid>,
    seen_nodes: &mut BTreeSet<Nid>,
    out: &mut Vec<RawInstance>,
) {
    if mod_id.is_null() || !seen_mods.insert(mod_id) {
        return;
    }
    let (is_standard, inst_ids, ext_ids) = match &sema.node(mod_id).data {
        Data::Module(m) => (m.is_standard, m.instances.clone(), m.extendees.clone()),
        _ => return,
    };
    if is_standard {
        return;
    }
    for inst_id in inst_ids {
        push_instance(sema, inst_id, out);
    }
    let op_defs = sema.module_op_defs(mod_id);
    for oid in op_defs {
        let body = match &sema.node(oid).data {
            Data::OpDef(def) => def.body,
            _ => continue,
        };
        collect_let_instances(sema, body, seen_nodes, out);
    }
    for ext_id in ext_ids {
        collect_instances_in_module(sema, ext_id, seen_mods, seen_nodes, out);
    }
}

fn collect_let_instances(
    sema: &Sema,
    node: Nid,
    seen_nodes: &mut BTreeSet<Nid>,
    out: &mut Vec<RawInstance>,
) {
    if node.is_null() || !seen_nodes.insert(node) {
        return;
    }
    match &sema.node(node).data {
        Data::LetIn(li) => {
            for &inst_id in &li.insts {
                push_instance(sema, inst_id, out);
            }
            for &def in &li.op_defs {
                if let Data::OpDef(od) = &sema.node(def).data {
                    collect_let_instances(sema, od.body, seen_nodes, out);
                }
            }
            collect_let_instances(sema, li.body, seen_nodes, out);
        }
        Data::Label(lb) => collect_let_instances(sema, lb.body, seen_nodes, out),
        Data::SubstIn(si) | Data::ApSubstIn(si) => {
            for s in &si.substs {
                collect_let_instances(sema, s.expr, seen_nodes, out);
            }
            collect_let_instances(sema, si.body, seen_nodes, out);
        }
        Data::OpAppl(appl) => {
            for &r in &appl.ranges {
                collect_let_instances(sema, r, seen_nodes, out);
            }
            for &o in &appl.operands {
                collect_let_instances(sema, o, seen_nodes, out);
            }
        }
        _ => {}
    }
}

fn push_instance(sema: &Sema, inst_id: Nid, out: &mut Vec<RawInstance>) {
    if inst_id.is_null() {
        return;
    }
    let Data::Instance(inst) = &sema.node(inst_id).data else {
        return;
    };
    if inst.module.is_null() {
        return;
    }
    let (abs_name, is_standard) = match &sema.node(inst.module).data {
        Data::Module(m) => (m.name.to_string(), m.is_standard),
        _ => return,
    };
    if is_standard {
        return;
    }
    let alias = inst.name.as_ref().map(|n| n.to_string());
    let mut mapped = BTreeSet::new();
    let mut subst_exprs = Vec::new();
    let mut subst_pairs = Vec::new();
    for subst in &inst.substs {
        if !subst.op.is_null() {
            let sym_name = sema.name(subst.op).to_string();
            if !sym_name.is_empty() {
                mapped.insert(sym_name.clone());
                if !subst.expr.is_null() {
                    subst_pairs.push((sym_name, subst.expr));
                }
            }
        }
        if !subst.expr.is_null() {
            subst_exprs.push(subst.expr);
        }
    }
    out.push(RawInstance {
        abstract_spec: abs_name,
        alias,
        module_id: inst.module,
        mapped_symbols: mapped.into_iter().collect(),
        subst_exprs,
        subst_pairs,
    });
}

fn collect_action_defs(sema: &mut Sema, root_mod: Nid) -> Vec<(String, Nid)> {
    let mut out = BTreeMap::new();
    let op_defs = sema.module_op_defs(root_mod);
    for oid in op_defs {
        let node = sema.node(oid);
        if node.lvl.level != ACTION_LEVEL {
            continue;
        }
        if let Data::OpDef(def) = &node.data {
            if !def.body.is_null() {
                out.entry(def.sym.name.to_string()).or_insert(oid);
            }
        }
    }
    out.into_iter().collect()
}

fn push_triple(out: &mut Vec<OntTriple>, subject: &str, predicate: &str, object: &str) {
    out.push(OntTriple {
        subject: subject.to_string(),
        predicate: predicate.to_string(),
        object: object.to_string(),
    });
}

fn spec_iri(name: &str) -> String {
    format!("{BASE_IRI}/spec/{}", encode_segment(name))
}

fn scoped_iri(kind: &str, scope: &str, name: &str) -> String {
    format!(
        "{BASE_IRI}/{kind}/{}/{}",
        encode_segment(scope),
        encode_segment(name)
    )
}

fn encode_segment(raw: &str) -> String {
    if raw == "." {
        return "%2E".to_string();
    }
    if raw == ".." {
        return "%2E%2E".to_string();
    }
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_alphanumeric() || matches!(ch, '-' | '_' | '.' | '~') {
            out.push(ch);
        } else {
            let mut buf = [0u8; 4];
            for &byte in ch.encode_utf8(&mut buf).as_bytes() {
                let _ = write!(out, "%{byte:02X}");
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_segment_escapes_non_iri_chars_dots_and_keeps_unicode() {
        assert_eq!(encode_segment("TypeOK"), "TypeOK");
        assert_eq!(encode_segment("Módulo"), "Módulo");
        assert_eq!(encode_segment("Bad Name<1>"), "Bad%20Name%3C1%3E");
        assert_eq!(encode_segment("a%b"), "a%25b");
        assert_eq!(encode_segment("."), "%2E");
        assert_eq!(encode_segment(".."), "%2E%2E");
    }
}
