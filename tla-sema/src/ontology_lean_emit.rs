use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::ontology_lean::{sanitize_ident, unique_ident};
use crate::ontology_lean_emit_ref::{
    emit_auto_theorem, emit_refinement, ensure_helpers, prime_expr, render_expr,
};
use crate::ontology_lean_ir::{LeanExpr, LeanFormulaStatus, LeanSpecSemantics};
use crate::ontology_lean_prove::can_auto_discharge;

pub(super) struct EmitStats {
    pub(super) discharged_count: usize,
    pub(super) pending_count: usize,
    pub(super) translated_formulas: usize,
}

pub(super) struct EmitCtx {
    pub(super) var_map: BTreeMap<String, String>,
    pub(super) const_map: BTreeMap<String, String>,
    pub(super) symbolic: BTreeSet<String>,
}

impl EmitCtx {
    pub(super) fn const_ref(&self, raw: &str) -> String {
        let ident = self.const_map.get(raw).map(String::as_str).unwrap_or(raw);
        if self.symbolic.contains(raw) {
            format!("cParams.{ident}")
        } else {
            format!("const_{ident}")
        }
    }

    pub(super) fn var_ref(&self, raw: &str, primed: bool) -> String {
        let ident = self.var_map.get(raw).map(String::as_str).unwrap_or(raw);
        if primed {
            format!("st'.{ident}")
        } else {
            format!("st.{ident}")
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_semantic_lean4(
    out: &mut String,
    sem: &LeanSpecSemantics,
    raw_vars: &[String],
    lean_vars: &[String],
    raw_invs: &[String],
    lean_invs: &[String],
    raw_refs: &[crate::ontology_port::RefinementEdge],
    ref_suffixes: &[String],
    total_obligations: usize,
) -> EmitStats {
    let var_map: BTreeMap<String, String> = raw_vars
        .iter()
        .cloned()
        .zip(lean_vars.iter().cloned())
        .collect();
    let mut used_consts = BTreeSet::new();
    let mut const_map = BTreeMap::new();
    for name in sem.const_types.keys() {
        let ident = unique_ident(&sanitize_ident(name), &mut used_consts);
        const_map.insert(name.clone(), ident);
    }
    let has_sym = !sem.symbolic_consts.is_empty();
    let sym_all_typed = sem
        .symbolic_consts
        .iter()
        .all(|c| sem.const_types.contains_key(c));
    if has_sym && !sym_all_typed {
        return EmitStats {
            discharged_count: 0,
            pending_count: total_obligations,
            translated_formulas: 0,
        };
    }

    let ctx = EmitCtx {
        var_map,
        const_map,
        symbolic: sem.symbolic_consts.clone(),
    };
    let c_param = if has_sym {
        "(cParams : Constants) "
    } else {
        ""
    };
    let c_arg = if has_sym { "cParams " } else { "" };

    let mut translated = 0usize;
    let mut discharged = 0usize;
    let mut helpers_emitted = false;
    let mut section_started = false;
    let mut start_section = |out: &mut String| {
        if !section_started {
            let _ = writeln!(out);
            let _ = writeln!(out, "section ConcreteSemantics");
            let _ = writeln!(out, "attribute [local instance] Classical.propDecidable");
            section_started = true;
        }
    };

    if has_sym {
        start_section(out);
        let _ = writeln!(out);
        let _ = writeln!(out, "structure Constants where");
        for name in &sem.symbolic_consts {
            if let (Some(ident), Some(ty)) = (ctx.const_map.get(name), sem.const_types.get(name)) {
                let _ = writeln!(out, "  {ident} : {}", ty.lean_name());
            }
        }
        let _ = writeln!(out, "deriving DecidableEq, Repr");
    }

    let mut concrete_const_defs = Vec::new();
    for (name, val) in &sem.const_values {
        if let (Some(ident), Some(ty)) = (ctx.const_map.get(name), val.infer_type()) {
            start_section(out);
            let def_name = format!("const_{ident}");
            let _ = writeln!(out);
            let _ = writeln!(
                out,
                "def {def_name} : {} := {}",
                ty.lean_name(),
                render_expr(val, false, &ctx)
            );
            concrete_const_defs.push(def_name);
        }
    }

    let assume_exprs: Vec<&LeanExpr> = sem
        .assumes
        .iter()
        .filter_map(|s| match s {
            LeanFormulaStatus::Translated(e) => Some(e),
            LeanFormulaStatus::Opaque(_) => None,
        })
        .collect();
    if !assume_exprs.is_empty() {
        start_section(out);
        translated += assume_exprs.len();
        let body = assume_exprs
            .iter()
            .map(|e| render_expr(e, true, &ctx))
            .collect::<Vec<_>>()
            .join(" ∧ ");
        let _ = writeln!(out);
        let _ = writeln!(out, "def specAssume {c_param}: Prop := {body}");
    }

    let init_expr = match &sem.init {
        Some(LeanFormulaStatus::Translated(e)) => {
            start_section(out);
            translated += 1;
            let _ = writeln!(out);
            let _ = writeln!(
                out,
                "def specInit {c_param}(st : State) : Prop :=\n  {}",
                render_expr(e, true, &ctx)
            );
            Some(e)
        }
        _ => None,
    };

    let next_expr = match &sem.next {
        Some(LeanFormulaStatus::Translated(e)) => {
            start_section(out);
            translated += 1;
            let _ = writeln!(out);
            let _ = writeln!(
                out,
                "def specNext {c_param}(st st' : State) : Prop :=\n  {}",
                render_expr(e, true, &ctx)
            );
            Some(e)
        }
        _ => None,
    };

    let mut inv_exprs: Vec<(String, String, Option<&LeanExpr>)> =
        Vec::with_capacity(raw_invs.len());
    for (raw, lean) in raw_invs.iter().zip(lean_invs.iter()) {
        let short = lean.strip_prefix("inv_").unwrap_or(lean).to_string();
        let expr = match sem.invariants.get(raw) {
            Some(LeanFormulaStatus::Translated(e)) => {
                start_section(out);
                translated += 1;
                let _ = writeln!(out);
                let _ = writeln!(
                    out,
                    "def specInv_{short} {c_param}(st : State) : Prop :=\n  {}",
                    render_expr(e, true, &ctx)
                );
                Some(e)
            }
            _ => None,
        };
        inv_exprs.push((lean.clone(), short, expr));
    }

    let all_invs_ok = inv_exprs.iter().all(|(_, _, e)| e.is_some());
    if let (Some(init_e), Some(next_e)) = (init_expr, next_expr) {
        if all_invs_ok {
            let _ = writeln!(out);
            let _ = writeln!(out, "def concreteModel {c_param}: SpecModel where");
            let _ = writeln!(out, "  init := specInit {c_arg}");
            let _ = writeln!(out, "  next := specNext {c_arg}");
            for (lean, short, _) in &inv_exprs {
                let _ = writeln!(out, "  {lean} := specInv_{short} {c_arg}");
            }

            let mut all_discharged = !inv_exprs.is_empty();
            for (_, short, opt_e) in &inv_exprs {
                let inv_e = opt_e.expect("checked all_invs_ok");
                let _ = writeln!(out);
                let _ = writeln!(
                    out,
                    "def obligation_init_{short} {c_param}: Prop :=\n  ∀ st : State, specInit {c_arg}st → specInv_{short} {c_arg}st"
                );
                let _ = writeln!(
                    out,
                    "def obligation_next_{short} {c_param}: Prop :=\n  ∀ st st' : State, specInv_{short} {c_arg}st → specNext {c_arg}st st' → specInv_{short} {c_arg}st'"
                );
                let _ = writeln!(
                    out,
                    "theorem concrete_safety_{short} {c_param}(O : ProofObligations (concreteModel {c_arg})) {{st : State}}"
                );
                let _ = writeln!(
                    out,
                    "    (h : Reachable (concreteModel {c_arg}) st) : specInv_{short} {c_arg}st :="
                );
                let _ = writeln!(out, "  safety_{short} (concreteModel {c_arg}) O h");

                let init_ok =
                    can_auto_discharge(&[init_e], inv_e, &sem.const_values, &sem.symbolic_consts);
                let next_ok = prime_expr(inv_e).as_ref().is_some_and(|ni| {
                    can_auto_discharge(
                        &[inv_e, next_e],
                        ni,
                        &sem.const_values,
                        &sem.symbolic_consts,
                    )
                });
                if init_ok || next_ok {
                    ensure_helpers(out, &mut helpers_emitted);
                }
                if init_ok {
                    let mut defs = vec!["specInit".to_string(), format!("specInv_{short}")];
                    defs.extend(concrete_const_defs.iter().cloned());
                    emit_auto_theorem(
                        out,
                        &format!("auto_init_establishes_{short}"),
                        &format!("obligation_init_{short} {c_arg}"),
                        c_param,
                        "intro st hInit",
                        &defs,
                        None,
                    );
                    discharged += 1;
                } else {
                    all_discharged = false;
                }
                if next_ok {
                    let mut defs = vec![format!("specInv_{short}"), "specNext".to_string()];
                    defs.extend(concrete_const_defs.iter().cloned());
                    emit_auto_theorem(
                        out,
                        &format!("auto_next_preserves_{short}"),
                        &format!("obligation_next_{short} {c_arg}"),
                        c_param,
                        "intro st st' hInv hNext",
                        &defs,
                        None,
                    );
                    discharged += 1;
                } else {
                    all_discharged = false;
                }
            }
            if all_discharged {
                let _ = writeln!(out);
                let _ = writeln!(
                    out,
                    "theorem concreteProofObligations {c_param}: ProofObligations (concreteModel {c_arg}) where"
                );
                for (_, short, _) in &inv_exprs {
                    let _ = writeln!(
                        out,
                        "  init_establishes_{short} := auto_init_establishes_{short} {c_arg}"
                    );
                    let _ = writeln!(
                        out,
                        "  next_preserves_{short} := auto_next_preserves_{short} {c_arg}"
                    );
                }
                for (_, short, _) in &inv_exprs {
                    let _ = writeln!(out);
                    let _ = writeln!(
                        out,
                        "theorem concrete_safety_{short}_proved {c_param}{{st : State}} (h : Reachable (concreteModel {c_arg}) st) : specInv_{short} {c_arg}st :="
                    );
                    let _ = writeln!(
                        out,
                        "  concrete_safety_{short} {c_arg}(concreteProofObligations {c_arg}) h"
                    );
                }
            }
        }
    }

    let mut used_refs = vec![false; raw_refs.len()];
    for rmap in &sem.refinement_maps {
        let Some(pos) = raw_refs.iter().enumerate().position(|(i, edge)| {
            !used_refs[i] && edge.abstract_spec == rmap.abstract_spec && edge.alias == rmap.alias
        }) else {
            continue;
        };
        used_refs[pos] = true;
        discharged += emit_refinement(
            out,
            rmap,
            &ref_suffixes[pos],
            init_expr,
            next_expr,
            all_invs_ok,
            sem,
            &ctx,
            c_param,
            c_arg,
            &concrete_const_defs,
            &mut helpers_emitted,
            &mut start_section,
        );
    }

    if section_started {
        let _ = writeln!(out);
        let _ = writeln!(out, "end ConcreteSemantics");
    }

    EmitStats {
        discharged_count: discharged,
        pending_count: total_obligations.saturating_sub(discharged),
        translated_formulas: translated,
    }
}
