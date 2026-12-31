use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::ontology_lean::{sanitize_ident, unique_ident};
use crate::ontology_lean_emit::EmitCtx;
use crate::ontology_lean_ir::{
    LeanBinOp, LeanExpr, LeanFormulaStatus, LeanQuantKind, LeanRefinementMap, LeanSpecSemantics,
    LeanType, LeanUnOp,
};
use crate::ontology_lean_prove::can_auto_discharge;

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_refinement(
    out: &mut String,
    rmap: &LeanRefinementMap,
    suffix: &str,
    init_expr: Option<&LeanExpr>,
    next_expr: Option<&LeanExpr>,
    all_invs_ok: bool,
    sem: &LeanSpecSemantics,
    ctx: &EmitCtx,
    c_param: &str,
    c_arg: &str,
    concrete_const_defs: &[String],
    helpers_emitted: &mut bool,
    start_section: &mut impl FnMut(&mut String),
) -> usize {
    if rmap.abs_variables.is_empty() {
        return 0;
    }
    let (LeanFormulaStatus::Translated(abs_init), LeanFormulaStatus::Translated(abs_next)) =
        (&rmap.abs_init, &rmap.abs_next)
    else {
        return 0;
    };
    let mut map_exprs = BTreeMap::new();
    for (vname, _) in &rmap.abs_variables {
        match rmap.subst_map.get(vname) {
            Some(LeanFormulaStatus::Translated(e)) => {
                map_exprs.insert(vname.clone(), e.clone());
            }
            _ => return 0,
        }
    }
    start_section(out);
    let mut used_abs = BTreeSet::new();
    let abs_var_map: BTreeMap<String, String> = rmap
        .abs_variables
        .iter()
        .map(|(v, _)| (v.clone(), unique_ident(&sanitize_ident(v), &mut used_abs)))
        .collect();
    let abs_ctx = EmitCtx {
        var_map: abs_var_map.clone(),
        const_map: BTreeMap::new(),
        symbolic: BTreeSet::new(),
    };
    let _ = writeln!(out);
    let _ = writeln!(out, "structure AbsState_{suffix} where");
    for (v, ty) in &rmap.abs_variables {
        let _ = writeln!(out, "  {} : {}", abs_var_map[v], ty.lean_name());
    }
    let _ = writeln!(out, "deriving DecidableEq, Repr");
    let _ = writeln!(
        out,
        "def absInit_{suffix} (st : AbsState_{suffix}) : Prop :=\n  {}",
        render_expr(abs_init, true, &abs_ctx)
    );
    let _ = writeln!(
        out,
        "def absNext_{suffix} (st st' : AbsState_{suffix}) : Prop :=\n  {}",
        render_expr(abs_next, true, &abs_ctx)
    );
    let _ = writeln!(
        out,
        "def concreteRefMap_{suffix} {c_param}(st : State) : AbsState_{suffix} where"
    );
    for (v, _) in &rmap.abs_variables {
        let _ = writeln!(
            out,
            "  {} := {}",
            abs_var_map[v],
            render_expr(&map_exprs[v], false, ctx)
        );
    }

    let (Some(init_e), Some(next_e)) = (init_expr, next_expr) else {
        return 0;
    };
    if !all_invs_ok {
        return 0;
    }
    let _ = writeln!(
        out,
        "def obligation_ref_init_{suffix} {c_param}: Prop :=\n  ∀ st : State, specInit {c_arg}st → absInit_{suffix} (concreteRefMap_{suffix} {c_arg}st)"
    );
    let _ = writeln!(
        out,
        "def obligation_ref_step_{suffix} {c_param}: Prop :=\n  ∀ st st' : State, specNext {c_arg}st st' → absNext_{suffix} (concreteRefMap_{suffix} {c_arg}st) (concreteRefMap_{suffix} {c_arg}st') ∨ concreteRefMap_{suffix} {c_arg}st' = concreteRefMap_{suffix} {c_arg}st"
    );

    let mut primed_map = BTreeMap::new();
    let mut stutter_eqs = Vec::new();
    for (v, e) in &map_exprs {
        let Some(pe) = prime_expr(e) else {
            return 0;
        };
        stutter_eqs.push(LeanExpr::Binary {
            op: LeanBinOp::Eq,
            lhs: Box::new(pe.clone()),
            rhs: Box::new(e.clone()),
        });
        primed_map.insert(v.clone(), pe);
    }
    let sub_abs_init = abs_init.substitute_vars(&map_exprs, &primed_map);
    let sub_abs_next = abs_next.substitute_vars(&map_exprs, &primed_map);
    let step_goal = LeanExpr::Binary {
        op: LeanBinOp::Or,
        lhs: Box::new(sub_abs_next),
        rhs: Box::new(LeanExpr::and_all(stutter_eqs)),
    };
    let init_ok = can_auto_discharge(
        &[init_e],
        &sub_abs_init,
        &sem.const_values,
        &sem.symbolic_consts,
    );
    let step_ok = can_auto_discharge(
        &[next_e],
        &step_goal,
        &sem.const_values,
        &sem.symbolic_consts,
    );
    if init_ok || step_ok {
        ensure_helpers(out, helpers_emitted);
    }
    let mut count = 0usize;
    if init_ok {
        let mut defs = vec![
            "specInit".to_string(),
            format!("absInit_{suffix}"),
            format!("concreteRefMap_{suffix}"),
        ];
        defs.extend(concrete_const_defs.iter().cloned());
        emit_auto_theorem(
            out,
            &format!("auto_ref_init_{suffix}"),
            &format!("obligation_ref_init_{suffix} {c_arg}"),
            c_param,
            "intro st hInit",
            &defs,
            None,
        );
        count += 1;
    }
    if step_ok {
        let mut defs = vec![
            "specNext".to_string(),
            format!("absNext_{suffix}"),
            format!("concreteRefMap_{suffix}"),
        ];
        defs.extend(concrete_const_defs.iter().cloned());
        let inj_tac = format!("simp only [AbsState_{suffix}.mk.injEq] at hNeg");
        emit_auto_theorem(
            out,
            &format!("auto_ref_step_{suffix}"),
            &format!("obligation_ref_step_{suffix} {c_arg}"),
            c_param,
            "intro st st' hStep",
            &defs,
            Some(&inj_tac),
        );
        count += 1;
    }
    if init_ok && step_ok {
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "def concreteRefinement_{suffix} {c_param}: RefinementTo_{suffix} (concreteModel {c_arg}) AbsState_{suffix} where"
        );
        let _ = writeln!(out, "  absInit := absInit_{suffix}");
        let _ = writeln!(out, "  absNext := absNext_{suffix}");
        let _ = writeln!(out, "  refMap := concreteRefMap_{suffix} {c_arg}");
        let _ = writeln!(out, "  ref_init := auto_ref_init_{suffix} {c_arg}");
        let _ = writeln!(out, "  ref_step := auto_ref_step_{suffix} {c_arg}");
        let _ = writeln!(
            out,
            "theorem concrete_refinement_preserves_reachable_{suffix}_proved {c_param}{{st : State}} (h : Reachable (concreteModel {c_arg}) st) : AbsReachable (absInit_{suffix}) (absNext_{suffix}) (concreteRefMap_{suffix} {c_arg}st) :="
        );
        let _ = writeln!(
            out,
            "  refinement_preserves_reachable_{suffix} (concreteModel {c_arg}) (concreteRefinement_{suffix} {c_arg}) h"
        );
    }
    count
}

pub(super) fn ensure_helpers(out: &mut String, emitted: &mut bool) {
    if *emitted {
        return;
    }
    *emitted = true;
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "private theorem tlcrs_not_and {{P Q : Prop}} (h : ¬(P ∧ Q)) : ¬P ∨ ¬Q := Classical.not_and_iff_not_or_not.mp h"
    );
    let _ = writeln!(
        out,
        "private theorem tlcrs_not_or {{P Q : Prop}} (h : ¬(P ∨ Q)) : ¬P ∧ ¬Q := not_or.mp h"
    );
    let _ = writeln!(
        out,
        "private theorem tlcrs_not_imp {{P Q : Prop}} (h : ¬(P → Q)) : P ∧ ¬Q := Classical.not_imp.mp h"
    );
    let _ = writeln!(
        out,
        "private theorem tlcrs_not_iff {{P Q : Prop}} (h : ¬(P ↔ Q)) : (P ∧ ¬Q) ∨ (¬P ∧ Q) := by by_cases hp : P <;> by_cases hq : Q <;> simp_all"
    );
    let _ = writeln!(
        out,
        "private theorem tlcrs_not_not {{P : Prop}} (h : ¬¬P) : P := Classical.not_not.mp h"
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_auto_theorem(
    out: &mut String,
    name: &str,
    prop_expr: &str,
    c_param: &str,
    intro: &str,
    defs: &[String],
    extra_tactic: Option<&str>,
) {
    let _ = writeln!(out);
    let _ = writeln!(out, "theorem {name} {c_param}: {prop_expr} := by");
    let _ = writeln!(out, "  {intro}");
    let _ = writeln!(out, "  dsimp [{}] at * <;> (", defs.join(", "));
    let _ = writeln!(out, "    apply Classical.byContradiction");
    let _ = writeln!(out, "    intro hNeg");
    if let Some(tac) = extra_tactic {
        let _ = writeln!(out, "    {tac}");
    }
    let _ = writeln!(out, "    repeat any_goals");
    let _ = writeln!(out, "      first");
    let _ = writeln!(
        out,
        "      | (have h := tlcrs_not_and ‹¬(_ ∧ _)›; clear ‹¬(_ ∧ _)›)"
    );
    let _ = writeln!(
        out,
        "      | (have h := tlcrs_not_or ‹¬(_ ∨ _)›; clear ‹¬(_ ∨ _)›)"
    );
    let _ = writeln!(
        out,
        "      | (have h := tlcrs_not_imp ‹¬(_ → _)›; clear ‹¬(_ → _)›)"
    );
    let _ = writeln!(
        out,
        "      | (have h := tlcrs_not_iff ‹¬(_ ↔ _)›; clear ‹¬(_ ↔ _)›)"
    );
    let _ = writeln!(out, "      | (have h := tlcrs_not_not ‹¬¬_›; clear ‹¬¬_›)");
    let _ = writeln!(out, "      | (cases ‹_ ∧ _›)");
    let _ = writeln!(out, "      | (cases ‹_ ∨ _›)");
    let _ = writeln!(out, "      | (cases ‹_ ↔ _›)");
    let _ = writeln!(out, "      | (split at *)");
    let _ = writeln!(out, "    all_goals first | omega | (simp_all; done)");
    let _ = writeln!(out, "  )");
}

pub(super) fn prime_expr(expr: &LeanExpr) -> Option<LeanExpr> {
    match expr {
        LeanExpr::StateVar { name, primed, ty } => (!*primed).then(|| LeanExpr::StateVar {
            name: name.clone(),
            primed: true,
            ty: *ty,
        }),
        LeanExpr::Unary { op, arg } => Some(LeanExpr::Unary {
            op: *op,
            arg: Box::new(prime_expr(arg)?),
        }),
        LeanExpr::Binary { op, lhs, rhs } => Some(LeanExpr::Binary {
            op: *op,
            lhs: Box::new(prime_expr(lhs)?),
            rhs: Box::new(prime_expr(rhs)?),
        }),
        LeanExpr::Ite {
            cond,
            then_expr,
            else_expr,
        } => Some(LeanExpr::Ite {
            cond: Box::new(prime_expr(cond)?),
            then_expr: Box::new(prime_expr(then_expr)?),
            else_expr: Box::new(prime_expr(else_expr)?),
        }),
        LeanExpr::Quant { .. } | LeanExpr::BoundVar { .. } => None,
        _ => Some(expr.clone()),
    }
}

pub(super) fn render_expr(expr: &LeanExpr, in_prop: bool, ctx: &EmitCtx) -> String {
    match expr {
        LeanExpr::IntLit(v) => format!("({v} : Int)"),
        LeanExpr::BoolLit(b) => match (in_prop, *b) {
            (true, true) => "True".to_string(),
            (true, false) => "False".to_string(),
            (false, true) => "true".to_string(),
            (false, false) => "false".to_string(),
        },
        LeanExpr::StrLit(s) => format!("\"{}\"", escape_lean_str(s)),
        LeanExpr::StateVar { name, primed, ty } => {
            let access = ctx.var_ref(name, *primed);
            if in_prop && *ty == LeanType::Bool {
                format!("({access} = true)")
            } else {
                access
            }
        }
        LeanExpr::ConstRef { name, ty } => {
            let access = ctx.const_ref(name);
            if in_prop && *ty == LeanType::Bool {
                format!("({access} = true)")
            } else {
                access
            }
        }
        LeanExpr::BoundVar { name, ty } => {
            let access = format!("bv_{}", sanitize_ident(name));
            if in_prop && *ty == LeanType::Bool {
                format!("({access} = true)")
            } else {
                access
            }
        }
        LeanExpr::Unary { op, arg } => match op {
            LeanUnOp::Neg => format!("(-{})", render_expr(arg, false, ctx)),
            LeanUnOp::Not => format!("(¬{})", render_expr(arg, true, ctx)),
        },
        LeanExpr::Binary { op, lhs, rhs } => {
            let sym = match op {
                LeanBinOp::Add => "+",
                LeanBinOp::Sub => "-",
                LeanBinOp::Mul => "*",
                LeanBinOp::Div => {
                    return format!(
                        "(Int.fdiv {} {})",
                        render_expr(lhs, false, ctx),
                        render_expr(rhs, false, ctx)
                    );
                }
                LeanBinOp::Mod => {
                    return format!(
                        "(Int.fmod {} {})",
                        render_expr(lhs, false, ctx),
                        render_expr(rhs, false, ctx)
                    );
                }
                LeanBinOp::Eq => "=",
                LeanBinOp::Ne => "≠",
                LeanBinOp::Lt => "<",
                LeanBinOp::Le => "≤",
                LeanBinOp::Gt => ">",
                LeanBinOp::Ge => "≥",
                LeanBinOp::And => "∧",
                LeanBinOp::Or => "∨",
                LeanBinOp::Implies => "→",
                LeanBinOp::Iff => "↔",
            };
            let lp = matches!(
                op,
                LeanBinOp::And | LeanBinOp::Or | LeanBinOp::Implies | LeanBinOp::Iff
            );
            format!(
                "({} {sym} {})",
                render_expr(lhs, lp, ctx),
                render_expr(rhs, lp, ctx)
            )
        }
        LeanExpr::Ite {
            cond,
            then_expr,
            else_expr,
        } => format!(
            "(if {} then {} else {})",
            render_expr(cond, true, ctx),
            render_expr(then_expr, in_prop, ctx),
            render_expr(else_expr, in_prop, ctx)
        ),
        LeanExpr::Quant {
            kind,
            var,
            ty,
            domain,
            body,
        } => {
            let bv = format!("bv_{}", sanitize_ident(var));
            let b = render_expr(body, true, ctx);
            match (kind, domain) {
                (LeanQuantKind::Forall, Some(d)) => {
                    format!(
                        "(∀ {bv} : {}, {} → {b})",
                        ty.lean_name(),
                        render_expr(d, true, ctx)
                    )
                }
                (LeanQuantKind::Forall, None) => format!("(∀ {bv} : {}, {b})", ty.lean_name()),
                (LeanQuantKind::Exists, Some(d)) => {
                    format!(
                        "(∃ {bv} : {}, {} ∧ {b})",
                        ty.lean_name(),
                        render_expr(d, true, ctx)
                    )
                }
                (LeanQuantKind::Exists, None) => format!("(∃ {bv} : {}, {b})", ty.lean_name()),
            }
        }
    }
}

fn escape_lean_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}
