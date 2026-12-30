use std::collections::BTreeSet;
use std::fmt::Write as _;

use crate::ontology_port::{OntLeanExport, SpecOntologyGraph};

const RESERVED_LEAN_IDENTS: &[&str] = &[
    "def",
    "theorem",
    "lemma",
    "where",
    "in",
    "let",
    "fun",
    "match",
    "with",
    "end",
    "structure",
    "inductive",
    "class",
    "instance",
    "namespace",
    "open",
    "import",
    "export",
    "section",
    "variable",
    "variables",
    "axiom",
    "constant",
    "noncomputable",
    "private",
    "protected",
    "partial",
    "unsafe",
    "by",
    "do",
    "if",
    "then",
    "else",
    "for",
    "return",
    "have",
    "show",
    "from",
    "at",
    "as",
    "of",
    "deriving",
    "extends",
    "type",
    "forall",
    "exists",
    "abbrev",
    "opaque",
    "mutual",
    "example",
    "sorry",
    "admit",
    "calc",
    "suffices",
    "macro",
    "syntax",
    "elab",
    "notation",
    "infix",
    "infixl",
    "infixr",
    "prefix",
    "postfix",
    "local",
    "scoped",
    "attribute",
    "universe",
    "universes",
    "nomatch",
    "set_option",
    "repeat",
    "while",
    "break",
    "continue",
    "mut",
    "try",
    "catch",
    "finally",
    "unless",
    "renaming",
    "hiding",
    "termination_by",
    "decreasing_by",
    "initialize",
    "builtin_initialize",
    "mk",
    "rec",
    "recOn",
    "casesOn",
    "noConfusion",
    "noConfusionType",
    "decEq",
    "Prop",
    "Type",
    "Sort",
    "Int",
    "Nat",
    "Bool",
    "Unit",
    "String",
    "True",
    "False",
    "State",
    "SpecModel",
    "Reachable",
    "AbsReachable",
    "ProofObligations",
    "init",
    "next",
    "trivial_ok",
    "unit",
    "absInit",
    "absNext",
    "refMap",
    "ref_init",
    "ref_step",
    "st",
    "cParams",
    "Constants",
    "specInit",
    "specNext",
    "specAssume",
    "concreteModel",
    "concreteProofObligations",
    "ConcreteSemantics",
    "tlcrs_not_and",
    "tlcrs_not_or",
    "tlcrs_not_imp",
    "tlcrs_not_iff",
    "tlcrs_not_not",
];

pub fn render_lean4(graph: &SpecOntologyGraph) -> OntLeanExport {
    let mod_name = sanitize_ident(&graph.module_name);
    let mut used_vars = BTreeSet::new();
    let vars: Vec<String> = graph
        .variables
        .iter()
        .map(|name| unique_ident(&sanitize_ident(name), &mut used_vars))
        .collect();
    let mut used_invs = BTreeSet::new();
    let invs: Vec<String> = graph
        .invariants
        .iter()
        .map(|name| {
            let base = format!("inv_{}", sanitize_ident_raw(name));
            unique_ident(&base, &mut used_invs)
        })
        .collect();
    let mut used_refs = BTreeSet::new();
    let ref_suffixes: Vec<String> = graph
        .refinements
        .iter()
        .map(|edge| {
            let base = match &edge.alias {
                Some(alias) if !alias.is_empty() => {
                    format!(
                        "{}_{}",
                        sanitize_ident_raw(&edge.abstract_spec),
                        sanitize_ident_raw(alias)
                    )
                }
                _ => sanitize_ident_raw(&edge.abstract_spec),
            };
            unique_ident(&base, &mut used_refs)
        })
        .collect();

    let mut out = String::new();
    let _ = writeln!(out, "namespace TlcRs.Export.{mod_name}");
    let _ = writeln!(out);
    let _ = writeln!(out, "structure State where");
    if vars.is_empty() {
        let _ = writeln!(out, "  unit : Unit := ()");
    } else {
        for (raw, var) in graph.variables.iter().zip(vars.iter()) {
            let ty = graph
                .lean_semantics
                .as_ref()
                .filter(|s| !s.untranslatable_vars.contains(raw))
                .and_then(|s| s.var_types.get(raw))
                .copied()
                .unwrap_or(crate::ontology_lean_ir::LeanType::Int);
            let _ = writeln!(out, "  {var} : {}", ty.lean_name());
        }
    }
    let _ = writeln!(out, "deriving DecidableEq, Repr");
    let _ = writeln!(out);
    let _ = writeln!(out, "structure SpecModel where");
    let _ = writeln!(out, "  init : State → Prop");
    let _ = writeln!(out, "  next : State → State → Prop");
    for inv in &invs {
        let _ = writeln!(out, "  {inv} : State → Prop");
    }
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "inductive Reachable (M : SpecModel) : State → Prop where"
    );
    let _ = writeln!(out, "  | init {{s}} : M.init s → Reachable M s");
    let _ = writeln!(
        out,
        "  | step {{s s'}} : Reachable M s → M.next s s' → Reachable M s'"
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "structure ProofObligations (M : SpecModel) : Prop where"
    );
    if invs.is_empty() {
        let _ = writeln!(out, "  trivial_ok : True := trivial");
    } else {
        for inv in &invs {
            let short = inv.strip_prefix("inv_").unwrap_or(inv);
            let _ = writeln!(
                out,
                "  init_establishes_{short} : ∀ s, M.init s → M.{inv} s"
            );
            let _ = writeln!(
                out,
                "  next_preserves_{short} : ∀ s s', M.{inv} s → M.next s s' → M.{inv} s'"
            );
        }
    }
    for inv in &invs {
        let short = inv.strip_prefix("inv_").unwrap_or(inv);
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "theorem safety_{short} (M : SpecModel) (O : ProofObligations M) {{s : State}}"
        );
        let _ = writeln!(out, "    (h : Reachable M s) : M.{inv} s := by");
        let _ = writeln!(out, "  induction h with");
        let _ = writeln!(out, "  | init hi => exact O.init_establishes_{short} _ hi");
        let _ = writeln!(
            out,
            "  | step _ hstep ih => exact O.next_preserves_{short} _ _ ih hstep"
        );
    }
    if !ref_suffixes.is_empty() {
        let _ = writeln!(out);
        let _ = writeln!(out, "inductive AbsReachable {{AbsState : Type}}");
        let _ = writeln!(
            out,
            "    (absInit : AbsState → Prop) (absNext : AbsState → AbsState → Prop) : AbsState → Prop where"
        );
        let _ = writeln!(
            out,
            "  | init {{a}} : absInit a → AbsReachable absInit absNext a"
        );
        let _ = writeln!(
            out,
            "  | step {{a a'}} : AbsReachable absInit absNext a → absNext a a' → AbsReachable absInit absNext a'"
        );
        for suffix in &ref_suffixes {
            let _ = writeln!(out);
            let _ = writeln!(
                out,
                "structure RefinementTo_{suffix} (M : SpecModel) (AbsState : Type) where"
            );
            let _ = writeln!(out, "  absInit : AbsState → Prop");
            let _ = writeln!(out, "  absNext : AbsState → AbsState → Prop");
            let _ = writeln!(out, "  refMap : State → AbsState");
            let _ = writeln!(out, "  ref_init : ∀ s, M.init s → absInit (refMap s)");
            let _ = writeln!(
                out,
                "  ref_step : ∀ s s', M.next s s' → absNext (refMap s) (refMap s') ∨ refMap s' = refMap s"
            );
            let _ = writeln!(out);
            let _ = writeln!(
                out,
                "theorem refinement_preserves_reachable_{suffix} (M : SpecModel) {{AbsState : Type}}"
            );
            let _ = writeln!(
                out,
                "    (R : RefinementTo_{suffix} M AbsState) {{s : State}}"
            );
            let _ = writeln!(
                out,
                "    (h : Reachable M s) : AbsReachable R.absInit R.absNext (R.refMap s) := by"
            );
            let _ = writeln!(out, "  induction h with");
            let _ = writeln!(
                out,
                "  | init hi => exact AbsReachable.init (R.ref_init _ hi)"
            );
            let _ = writeln!(out, "  | step _ hstep ih =>");
            let _ = writeln!(out, "    cases R.ref_step _ _ hstep with");
            let _ = writeln!(out, "    | inl hnext => exact AbsReachable.step ih hnext");
            let _ = writeln!(out, "    | inr hstut => exact hstut ▸ ih");
        }
    }
    let _ = writeln!(out);
    let obligation_count = 2 * graph.invariants.len() + 2 * graph.refinements.len();
    let (discharged_count, pending_count, translated_formulas) = match &graph.lean_semantics {
        Some(sem) => {
            let stats = crate::ontology_lean_emit::emit_semantic_lean4(
                &mut out,
                sem,
                &graph.variables,
                &vars,
                &graph.invariants,
                &invs,
                &graph.refinements,
                &ref_suffixes,
                obligation_count,
            );
            (
                stats.discharged_count,
                stats.pending_count,
                stats.translated_formulas,
            )
        }
        None => (0, obligation_count, 0),
    };

    let _ = writeln!(out);
    let _ = writeln!(out, "end TlcRs.Export.{mod_name}");

    OntLeanExport {
        module_name: mod_name,
        body: out,
        obligation_count,
        discharged_count,
        pending_count,
        translated_formulas,
    }
}

fn sanitize_ident_raw(raw: &str) -> String {
    let mut s = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            s.push(ch);
        } else {
            s.push('_');
        }
    }
    if s.is_empty() {
        "tla_item".to_string()
    } else if s == "_" {
        "tla_underscore".to_string()
    } else if s.as_bytes()[0].is_ascii_digit() {
        format!("tla_{s}")
    } else {
        s
    }
}

pub(crate) fn sanitize_ident(raw: &str) -> String {
    let s = sanitize_ident_raw(raw);
    if RESERVED_LEAN_IDENTS.contains(&s.as_str()) {
        format!("tla_{s}")
    } else {
        s
    }
}

pub(crate) fn unique_ident(base: &str, used: &mut BTreeSet<String>) -> String {
    if used.insert(base.to_string()) {
        return base.to_string();
    }
    let mut idx = 2usize;
    loop {
        let candidate = format!("{base}_{idx}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
        idx += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ontology_port::RefinementEdge;

    fn base_graph() -> SpecOntologyGraph {
        SpecOntologyGraph {
            module_name: "TwoPhase".to_string(),
            variables: Vec::new(),
            constants: Vec::new(),
            invariants: Vec::new(),
            properties: Vec::new(),
            actions: Vec::new(),
            extendees: Vec::new(),
            refinements: Vec::new(),
            blast_radius: Vec::new(),
            triples: Vec::new(),
            lean_semantics: None,
        }
    }

    #[test]
    fn lean4_empty_spec_emits_trivial_obligation() {
        let export = render_lean4(&base_graph());
        assert_eq!(export.module_name, "TwoPhase");
        assert_eq!(export.obligation_count, 0);
        assert!(export.body.contains("unit : Unit := ()"));
        assert!(export.body.contains("trivial_ok : True := trivial"));
        assert!(!export.body.contains("AbsReachable"));
    }

    #[test]
    fn lean4_sanitizes_keywords_underscore_and_deduplicates_collisions() {
        let mut graph = base_graph();
        graph.module_name = "_".to_string();
        graph.variables = vec![
            "_".to_string(),
            "forall".to_string(),
            "sorry".to_string(),
            "mk".to_string(),
            "1x".to_string(),
            "a-b".to_string(),
            "a_b".to_string(),
        ];
        graph.invariants = vec![
            "TypeOK".to_string(),
            "Type-OK".to_string(),
            "Type_OK".to_string(),
        ];
        graph.refinements = vec![
            RefinementEdge {
                impl_spec: "M".to_string(),
                abstract_spec: "Abs".to_string(),
                alias: Some("A1".to_string()),
                mapped_symbols: Vec::new(),
            },
            RefinementEdge {
                impl_spec: "M".to_string(),
                abstract_spec: "Abs".to_string(),
                alias: Some("A1".to_string()),
                mapped_symbols: Vec::new(),
            },
        ];
        let export = render_lean4(&graph);
        assert_eq!(export.module_name, "tla_underscore");
        assert_eq!(export.obligation_count, 10);
        assert!(export.body.contains("tla_underscore : Int"));
        assert!(export.body.contains("tla_forall : Int"));
        assert!(export.body.contains("tla_sorry : Int"));
        assert!(export.body.contains("tla_mk : Int"));
        assert!(export.body.contains("tla_1x : Int"));
        assert!(export.body.contains("a_b : Int"));
        assert!(export.body.contains("a_b_2 : Int"));
        assert!(export.body.contains("inv_TypeOK : State → Prop"));
        assert!(export.body.contains("inv_Type_OK : State → Prop"));
        assert!(export.body.contains("inv_Type_OK_2 : State → Prop"));
        assert!(export.body.contains("RefinementTo_Abs_A1"));
        assert!(export.body.contains("RefinementTo_Abs_A1_2"));
        assert_eq!(export.body.matches("inductive AbsReachable").count(), 1);
    }
}
