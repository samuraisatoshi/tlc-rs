use std::collections::BTreeSet;
use std::fmt::Write as _;

use tla_sema::ontology_lean_ir::{
    LeanBinOp, LeanExpr, LeanFormulaStatus, LeanQuantKind, LeanSpecSemantics, LeanType, LeanUnOp,
};

pub fn emit_smt2(
    module_name: &str,
    sem: &LeanSpecSemantics,
    invariants: &[(String, LeanExpr)],
) -> String {
    let logic = select_logic(sem, invariants);
    let mut out = String::new();
    let _ = writeln!(out, "(set-logic {logic})");
    let _ = writeln!(
        out,
        "(set-info :source |tlc-rs Wave 4 Track 4D {module_name}|)"
    );
    for (name, ty) in &sem.const_types {
        let _ = writeln!(out, "(declare-const {} {})", quote_sym(name), smt_sort(*ty));
    }
    for (name, ty) in &sem.var_types {
        let _ = writeln!(out, "(declare-const {} {})", quote_sym(name), smt_sort(*ty));
        let primed = format!("{name}'");
        let _ = writeln!(
            out,
            "(declare-const {} {})",
            quote_sym(&primed),
            smt_sort(*ty)
        );
    }
    for (name, val) in &sem.const_values {
        if sem.const_types.contains_key(name) {
            let _ = writeln!(out, "(assert (= {} {}))", quote_sym(name), render_expr(val));
        }
    }
    for assume in &sem.assumes {
        if let LeanFormulaStatus::Translated(expr) = assume {
            let _ = writeln!(out, "(assert {})", render_expr(expr));
        }
    }
    let init_expr = match &sem.init {
        Some(LeanFormulaStatus::Translated(e)) => Some(e),
        _ => None,
    };
    let next_expr = match &sem.next {
        Some(LeanFormulaStatus::Translated(e)) => Some(e),
        _ => None,
    };
    if let Some(init) = init_expr {
        for (inv_name, inv_expr) in invariants {
            let _ = writeln!(out, "(echo \"obligation:init:{}\")", escape_str(inv_name));
            out.push_str("(push 1)\n");
            let _ = writeln!(out, "(assert {})", render_expr(init));
            let _ = writeln!(out, "(assert (not {}))", render_expr(inv_expr));
            out.push_str("(check-sat)\n(pop 1)\n");
        }
    }
    if let Some(next) = next_expr {
        for (inv_name, inv_expr) in invariants {
            let primed_inv = super::prime_expr(inv_expr);
            let _ = writeln!(out, "(echo \"obligation:step:{}\")", escape_str(inv_name));
            out.push_str("(push 1)\n");
            for (_, all_inv) in invariants {
                let _ = writeln!(out, "(assert {})", render_expr(all_inv));
            }
            let _ = writeln!(out, "(assert {})", render_expr(next));
            let _ = writeln!(out, "(assert (not {}))", render_expr(&primed_inv));
            out.push_str("(check-sat)\n(pop 1)\n");
        }
    }
    out
}

fn select_logic(sem: &LeanSpecSemantics, invariants: &[(String, LeanExpr)]) -> &'static str {
    let mut has_str = sem
        .var_types
        .values()
        .chain(sem.const_types.values())
        .any(|t| *t == LeanType::Str);
    let mut has_non_linear = false;
    let mut has_quant = false;
    let mut visit_all = |e: &LeanExpr| {
        scan_expr(e, &mut has_str, &mut has_non_linear, &mut has_quant);
    };
    for a in &sem.assumes {
        if let LeanFormulaStatus::Translated(e) = a {
            visit_all(e);
        }
    }
    if let Some(LeanFormulaStatus::Translated(e)) = &sem.init {
        visit_all(e);
    }
    if let Some(LeanFormulaStatus::Translated(e)) = &sem.next {
        visit_all(e);
    }
    for (_, e) in invariants {
        visit_all(e);
    }
    if has_quant {
        "ALL"
    } else if has_non_linear && has_str {
        "QF_SNIA"
    } else if has_non_linear {
        "QF_NIA"
    } else if has_str {
        "QF_SLIA"
    } else {
        "QF_LIA"
    }
}

fn scan_expr(expr: &LeanExpr, has_str: &mut bool, has_nl: &mut bool, has_quant: &mut bool) {
    match expr {
        LeanExpr::StrLit(_) => *has_str = true,
        LeanExpr::Unary { arg, .. } => scan_expr(arg, has_str, has_nl, has_quant),
        LeanExpr::Binary { op, lhs, rhs } => {
            match op {
                LeanBinOp::Div | LeanBinOp::Mod => *has_nl = true,
                LeanBinOp::Mul
                    if !matches!(lhs.as_ref(), LeanExpr::IntLit(_))
                        && !matches!(rhs.as_ref(), LeanExpr::IntLit(_)) =>
                {
                    *has_nl = true;
                }
                _ => {}
            }
            scan_expr(lhs, has_str, has_nl, has_quant);
            scan_expr(rhs, has_str, has_nl, has_quant);
        }
        LeanExpr::Ite {
            cond,
            then_expr,
            else_expr,
        } => {
            scan_expr(cond, has_str, has_nl, has_quant);
            scan_expr(then_expr, has_str, has_nl, has_quant);
            scan_expr(else_expr, has_str, has_nl, has_quant);
        }
        LeanExpr::Quant { domain, body, .. } => {
            *has_quant = true;
            if let Some(d) = domain {
                scan_expr(d, has_str, has_nl, has_quant);
            }
            scan_expr(body, has_str, has_nl, has_quant);
        }
        _ => {}
    }
}

fn smt_sort(ty: LeanType) -> &'static str {
    match ty {
        LeanType::Int => "Int",
        LeanType::Bool => "Bool",
        LeanType::Str => "String",
    }
}

fn quote_sym(name: &str) -> String {
    let clean: String = name.chars().filter(|&c| c != '|' && c != '\\').collect();
    if !clean.is_empty()
        && clean.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !clean.chars().next().is_some_and(|c| c.is_ascii_digit())
        && !is_reserved(&clean)
    {
        clean
    } else {
        format!("|{clean}|")
    }
}

fn is_reserved(name: &str) -> bool {
    matches!(
        name,
        "true"
            | "false"
            | "and"
            | "or"
            | "not"
            | "ite"
            | "let"
            | "exists"
            | "forall"
            | "assert"
            | "check-sat"
            | "div"
            | "mod"
            | "Int"
            | "Bool"
            | "String"
            | "Real"
    )
}

fn escape_str(s: &str) -> String {
    s.replace('"', "\"\"")
}

pub fn render_expr(expr: &LeanExpr) -> String {
    match expr {
        LeanExpr::IntLit(v) if *v < 0 => format!("(- {})", i128::from(*v).unsigned_abs()),
        LeanExpr::IntLit(v) => v.to_string(),
        LeanExpr::BoolLit(b) => if *b { "true" } else { "false" }.to_string(),
        LeanExpr::StrLit(s) => format!("\"{}\"", escape_str(s)),
        LeanExpr::StateVar { name, primed, .. } => {
            if *primed {
                quote_sym(&format!("{name}'"))
            } else {
                quote_sym(name)
            }
        }
        LeanExpr::ConstRef { name, .. } | LeanExpr::BoundVar { name, .. } => quote_sym(name),
        LeanExpr::Unary {
            op: LeanUnOp::Neg,
            arg,
        } => format!("(- {})", render_expr(arg)),
        LeanExpr::Unary {
            op: LeanUnOp::Not,
            arg,
        } => format!("(not {})", render_expr(arg)),
        LeanExpr::Binary { op, lhs, rhs } => {
            let l = render_expr(lhs);
            let r = render_expr(rhs);
            match op {
                LeanBinOp::Add => format!("(+ {l} {r})"),
                LeanBinOp::Sub => format!("(- {l} {r})"),
                LeanBinOp::Mul => format!("(* {l} {r})"),
                LeanBinOp::Div => format!("(div {l} {r})"),
                LeanBinOp::Mod => format!("(mod {l} {r})"),
                LeanBinOp::Eq => format!("(= {l} {r})"),
                LeanBinOp::Ne => format!("(distinct {l} {r})"),
                LeanBinOp::Lt => format!("(< {l} {r})"),
                LeanBinOp::Le => format!("(<= {l} {r})"),
                LeanBinOp::Gt => format!("(> {l} {r})"),
                LeanBinOp::Ge => format!("(>= {l} {r})"),
                LeanBinOp::And => format!("(and {l} {r})"),
                LeanBinOp::Or => format!("(or {l} {r})"),
                LeanBinOp::Implies => format!("(=> {l} {r})"),
                LeanBinOp::Iff => format!("(= {l} {r})"),
            }
        }
        LeanExpr::Ite {
            cond,
            then_expr,
            else_expr,
        } => format!(
            "(ite {} {} {})",
            render_expr(cond),
            render_expr(then_expr),
            render_expr(else_expr)
        ),
        LeanExpr::Quant {
            kind,
            var,
            ty,
            domain,
            body,
        } => {
            let q = match kind {
                LeanQuantKind::Forall => "forall",
                LeanQuantKind::Exists => "exists",
            };
            let b = render_expr(body);
            let guarded = match domain {
                Some(d) if *kind == LeanQuantKind::Forall => {
                    format!("(=> {} {b})", render_expr(d))
                }
                Some(d) => format!("(and {} {b})", render_expr(d)),
                None => b,
            };
            format!("({q} (({} {})) {guarded})", quote_sym(var), smt_sort(*ty))
        }
    }
}

pub fn collect_vars_in_expr(expr: &LeanExpr, out: &mut BTreeSet<(String, bool, LeanType)>) {
    match expr {
        LeanExpr::StateVar { name, primed, ty } => {
            out.insert((name.clone(), *primed, *ty));
        }
        LeanExpr::Unary { arg, .. } => collect_vars_in_expr(arg, out),
        LeanExpr::Binary { lhs, rhs, .. } => {
            collect_vars_in_expr(lhs, out);
            collect_vars_in_expr(rhs, out);
        }
        LeanExpr::Ite {
            cond,
            then_expr,
            else_expr,
        } => {
            collect_vars_in_expr(cond, out);
            collect_vars_in_expr(then_expr, out);
            collect_vars_in_expr(else_expr, out);
        }
        LeanExpr::Quant { domain, body, .. } => {
            if let Some(d) = domain {
                collect_vars_in_expr(d, out);
            }
            collect_vars_in_expr(body, out);
        }
        _ => {}
    }
}
