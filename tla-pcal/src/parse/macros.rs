//! Expansão das macros do PlusCal: a macro não vira nó do AST, ela é substituída nas chamadas.
//!
//! Porte de 'ParseAlgorithm.ExpandMacrosInStmtSeq', 'ExpandMacroCall', 'SubstituteInStmt' e de
//! 'TLAExpr.substituteForAll': cada parâmetro vira os tokens do argumento, com parênteses quando
//! a expressão e o argumento têm mais de um token.

use crate::ast::Assign;
use crate::expr::Expr;
use crate::token::{Token, BUILTIN, IDENT, STRING};

use super::stmt::{RawKind, RawStmt};

/// Uma macro declarada por 'macro Nome(params) { corpo }'; o corpo já vem com as macros
/// anteriores expandidas, como no 'GetMacro' do jar.
pub(super) struct RawMacro {
    pub(super) name: String,
    pub(super) params: Vec<String>,
    pub(super) body: Vec<RawStmt>,
}

/// 'ExpandMacrosInStmtSeq': troca cada chamada pela expansão do corpo, em qualquer profundidade.
pub(super) fn expand_body(body: &mut Vec<RawStmt>, macros: &[RawMacro]) -> Result<(), String> {
    let sequence = std::mem::take(body);
    *body = expand_seq(sequence, macros)?;
    Ok(())
}

fn expand_seq(sequence: Vec<RawStmt>, macros: &[RawMacro]) -> Result<Vec<RawStmt>, String> {
    let mut out = Vec::with_capacity(sequence.len());
    for mut stmt in sequence {
        let label = stmt.label.clone();
        let site = (stmt.line, stmt.col);
        let kind = stmt.kind;
        stmt.kind = match kind {
            RawKind::MacroCall { name, args } => {
                let mut expansion = expand_call(&name, &args, macros, site)?;
                if let Some(first) = expansion.first_mut() {
                    first.label = label;
                }
                out.append(&mut expansion);
                continue;
            }
            RawKind::If { test, then, els } => RawKind::If {
                test,
                then: expand_seq(then, macros)?,
                els: expand_seq(els, macros)?,
            },
            RawKind::Either { clauses } => RawKind::Either {
                clauses: clauses
                    .into_iter()
                    .map(|clause| expand_seq(clause, macros))
                    .collect::<Result<Vec<_>, String>>()?,
            },
            RawKind::While { test, body } => RawKind::While {
                test,
                body: expand_seq(body, macros)?,
            },
            RawKind::With {
                var,
                eq_or_in,
                exp,
                body,
            } => RawKind::With {
                var,
                eq_or_in,
                exp,
                body: expand_seq(body, macros)?,
            },
            other => other,
        };
        out.push(stmt);
    }
    Ok(out)
}

/// 'ExpandMacroCall': a última macro com o nome (o jar sobrescreve a definição anterior). A
/// expansão herda a posição da chamada em 'macro_site', como o jar faz em 'SubstituteInStmt'.
fn expand_call(
    name: &str,
    args: &[Expr],
    macros: &[RawMacro],
    site: (usize, usize),
) -> Result<Vec<RawStmt>, String> {
    let definition = macros
        .iter()
        .rev()
        .find(|candidate| candidate.name == name)
        .ok_or_else(|| format!("macro '{name}' não definida"))?;
    if definition.params.len() != args.len() {
        // `ExpandMacroCall`: a mensagem e a posição da chamada, sem o `at` do `AST.location()`.
        return Err(crate::error::unrecoverable(&format!(
            "Macro {name} called with wrong number of arguments at \n    {}",
            crate::error::location(site.0, site.1)
        )));
    }
    let expansion: Result<Vec<RawStmt>, String> = definition
        .body
        .iter()
        .map(|stmt| substitute_stmt(stmt, args, &definition.params))
        .collect();
    Ok(expansion?
        .into_iter()
        .map(|mut stmt| {
            stmt.macro_site = Some(site);
            stmt
        })
        .collect())
}

/// 'CheckForDuplicateMacros'.
pub(super) fn check_duplicates(macros: &[RawMacro]) -> Result<(), String> {
    for (index, macro_def) in macros.iter().enumerate() {
        if macros[index + 1..]
            .iter()
            .any(|other| other.name == macro_def.name)
        {
            return Err(format!(
                "macro '{}' definida mais de uma vez",
                macro_def.name
            ));
        }
    }
    Ok(())
}

fn substitute_seq(
    sequence: &[RawStmt],
    args: &[Expr],
    params: &[String],
) -> Result<Vec<RawStmt>, String> {
    sequence
        .iter()
        .map(|stmt| substitute_stmt(stmt, args, params))
        .collect()
}

/// 'SubstituteInStmt': o mesmo comando com os parâmetros trocados pelos argumentos.
fn substitute_stmt(stmt: &RawStmt, args: &[Expr], params: &[String]) -> Result<RawStmt, String> {
    let kind = match &stmt.kind {
        RawKind::Assignment(ass) => RawKind::Assignment(
            ass.iter()
                .map(|single| substitute_assign(single, args, params))
                .collect::<Result<Vec<_>, String>>()?,
        ),
        RawKind::If { test, then, els } => RawKind::If {
            test: substitute_expr(test, args, params),
            then: substitute_seq(then, args, params)?,
            els: substitute_seq(els, args, params)?,
        },
        RawKind::Either { clauses } => RawKind::Either {
            clauses: clauses
                .iter()
                .map(|clause| substitute_seq(clause, args, params))
                .collect::<Result<Vec<_>, String>>()?,
        },
        RawKind::While { test, body } => RawKind::While {
            test: substitute_expr(test, args, params),
            body: substitute_seq(body, args, params)?,
        },
        RawKind::With {
            var,
            eq_or_in,
            exp,
            body,
        } => RawKind::With {
            var: var.clone(),
            eq_or_in: eq_or_in.clone(),
            exp: substitute_expr(exp, args, params),
            body: substitute_seq(body, args, params)?,
        },
        RawKind::When(exp) => RawKind::When(substitute_expr(exp, args, params)),
        RawKind::Print(exp) => RawKind::Print(substitute_expr(exp, args, params)),
        RawKind::Assert(exp) => RawKind::Assert(substitute_expr(exp, args, params)),
        RawKind::Call {
            return_to,
            to,
            args: call_args,
        } => RawKind::Call {
            return_to: return_to.clone(),
            to: to.clone(),
            args: substitute_args(call_args, args, params),
        },
        RawKind::CallReturn {
            from,
            to,
            args: call_args,
        } => RawKind::CallReturn {
            from: from.clone(),
            to: to.clone(),
            args: substitute_args(call_args, args, params),
        },
        RawKind::CallGoto {
            after,
            to,
            args: call_args,
        } => RawKind::CallGoto {
            after: after.clone(),
            to: to.clone(),
            args: substitute_args(call_args, args, params),
        },
        RawKind::Skip => RawKind::Skip,
        RawKind::Return { from } => RawKind::Return { from: from.clone() },
        RawKind::Goto { to } => RawKind::Goto { to: to.clone() },
        RawKind::MacroCall {
            name,
            args: call_args,
        } => RawKind::MacroCall {
            name: name.clone(),
            args: substitute_args(call_args, args, params),
        },
    };
    Ok(RawStmt {
        label: stmt.label.clone(),
        kind,
        line: stmt.line,
        col: stmt.col,
        macro_site: stmt.macro_site,
    })
}

fn substitute_args(expressions: &[Expr], args: &[Expr], params: &[String]) -> Vec<Expr> {
    expressions
        .iter()
        .map(|expr| substitute_expr(expr, args, params))
        .collect()
}

/// 'SubstituteInSingleAssign': o lado direito, o índice e o nome da variável.
fn substitute_assign(assign: &Assign, args: &[Expr], params: &[String]) -> Result<Assign, String> {
    let rhs = substitute_expr(&assign.rhs, args, params);
    let sub = if is_blank(&assign.sub) {
        assign.sub.clone()
    } else {
        substitute_expr(&assign.sub, args, params)
    };
    let Some(index) = params.iter().position(|param| *param == assign.var) else {
        return Ok(Assign {
            var: assign.var.clone(),
            sub,
            rhs,
            line: assign.line,
            col: assign.col,
        });
    };
    let tokens = flatten(&args[index]);
    let first = tokens
        .first()
        .ok_or_else(|| format!("argumento vazio para a variável '{}'", assign.var))?;
    if first.kind != IDENT {
        return Err(format!(
            "a expansão da macro troca '{}' por uma variável de atribuição",
            first.text
        ));
    }
    if tokens.len() == 1 {
        return Ok(Assign {
            var: first.text.clone(),
            sub,
            rhs,
            line: assign.line,
            col: assign.col,
        });
    }
    // O resto do argumento ('x[0]' em 'y[i] := ...') vira, ou é preposto ao, índice.
    // O jar normaliza o argumento, tira o primeiro token e normaliza de novo.
    let mut rest = normalize(args[index].clone());
    if let Some(line) = rest.lines.first_mut() {
        if !line.is_empty() {
            line.remove(0);
        }
    }
    let mut sub_tokens = flatten(&normalize(rest));
    if !is_blank(&sub) {
        // `TLAExpr.prepend(_, 0)`: o índice antigo começa logo depois do que veio do argumento.
        let mut tail = flatten(&normalize(sub));
        if let (Some(last), Some(first)) = (sub_tokens.last(), tail.first()) {
            let shift = (last.column + last.width()).saturating_sub(first.column);
            for token in &mut tail {
                token.column += shift;
            }
        }
        sub_tokens.extend(tail);
    }
    Ok(Assign {
        var: first.text.clone(),
        sub: flat(sub_tokens),
        rhs,
        line: assign.line,
        col: assign.col,
    })
}

/// `TLAExpr.normalize`: tira as linhas vazias das pontas e o menor começo de linha.
fn normalize(expr: Expr) -> Expr {
    let mut lines = expr.lines;
    while lines.first().map(|line| line.is_empty()).unwrap_or(false) {
        lines.remove(0);
    }
    while lines.last().map(|line| line.is_empty()).unwrap_or(false) {
        lines.pop();
    }
    let min = lines
        .iter()
        .filter_map(|line| line.first().map(|token| token.column))
        .min()
        .unwrap_or(0);
    for line in &mut lines {
        for token in line {
            token.column -= min;
        }
    }
    Expr::new(lines)
}

/// 'TLAExpr.substituteForAll': troca, numa passada só, todo identificador que é parâmetro.
/// As linhas do corpo da macro continuam linhas; um argumento com mais de uma linha abre linhas
/// novas (`substituteAt`, caso 2), e a cauda da linha do corpo continua na última delas.
fn substitute_expr(expr: &Expr, args: &[Expr], params: &[String]) -> Expr {
    let flat = flatten(expr);
    let verbatim = verbatim_positions(&flat);
    let one_token = flat.len() == 1;
    let mut out: Vec<Vec<Token>> = Vec::new();
    let mut index = 0;
    for tokens in &expr.lines {
        out.push(Vec::new());
        let mut shift = 0i64;
        for original in tokens {
            let verbatim_here = verbatim[index];
            index += 1;
            let mut token = original.clone();
            token.column = moved(token.column, shift);
            if verbatim_here || token.kind == STRING {
                push(&mut out, token);
                continue;
            }
            let Some(at) = params.iter().position(|param| param == &token.text) else {
                push(&mut out, token);
                continue;
            };
            let argument = flatten(&args[at]);
            match argument.len() {
                0 => {}
                1 => {
                    shift += argument[0].width() as i64 - token.width() as i64;
                    push(
                        &mut out,
                        Token::new(argument[0].text.clone(), token.column, argument[0].kind),
                    );
                }
                _ if one_token => {
                    out = args[at].lines.clone();
                }
                _ => {
                    push(&mut out, Token::new("(", token.column, BUILTIN));
                    let first = argument[0].column;
                    let base = token.column + 1;
                    for (number, line) in args[at].lines.iter().enumerate() {
                        if number > 0 {
                            out.push(Vec::new());
                        }
                        for extra in line {
                            let column = base + extra.column.saturating_sub(first);
                            shift = column as i64 + extra.width() as i64
                                - (token.column + token.width()) as i64;
                            push(&mut out, Token::new(extra.text.clone(), column, extra.kind));
                        }
                    }
                    let end = token.column + token.width();
                    let paren = moved(end, shift);
                    push(&mut out, Token::new(")", paren, BUILTIN));
                    // O `)` ocupa uma coluna, e o espaço até o token seguinte é o do código. O
                    // deslocamento é sobre a coluna original (as trocas anteriores já somaram).
                    shift = paren as i64 + 1 - (original.column + original.width()) as i64;
                }
            }
        }
    }
    Expr::new(out)
}

/// A coluna deslocada pela largura do que foi trocado (o `substituteAt` preserva o espaço).
fn moved(column: usize, shift: i64) -> usize {
    if shift >= 0 {
        column + shift as usize
    } else {
        column.saturating_sub((-shift) as usize)
    }
}

/// Os tokens que a substituição copia sem tocar: o nome de um campo de registro e o que o segue
/// a um ponto. O jar os encontra pela sequência inteira, não por linha.
fn verbatim_positions(flat: &[Token]) -> Vec<bool> {
    let mut verbatim = vec![false; flat.len()];
    let mut at = 0;
    while at < flat.len() {
        if flat[at].kind != STRING && flat[at].text == "." && at + 1 < flat.len() {
            verbatim[at] = true;
            verbatim[at + 1] = true;
            at += 2;
        } else if flat[at].kind != STRING
            && matches!(flat[at].text.as_str(), "[" | ",")
            && is_record_label(flat, at)
        {
            verbatim[at] = true;
            verbatim[at + 1] = true;
            verbatim[at + 2] = true;
            at += 3;
        } else {
            at += 1;
        }
    }
    verbatim
}

/// Acrescenta o token à última linha em construção.
fn push(lines: &mut [Vec<Token>], token: Token) {
    if let Some(line) = lines.last_mut() {
        line.push(token);
    }
}

/// 'findNextInstanceIn': 'id' depois de '[' ou ',' e antes de ':' ou '|->' é rótulo de registro.
fn is_record_label(tokens: &[Token], at: usize) -> bool {
    match tokens.get(at + 2) {
        Some(next) => next.kind != STRING && matches!(next.text.as_str(), ":" | "|->"),
        None => false,
    }
}

/// Todos os tokens da expressão numa linha só: o dump normalizado não enxerga as quebras.
fn flatten(expr: &Expr) -> Vec<Token> {
    expr.lines.iter().flatten().cloned().collect()
}

fn flat(tokens: Vec<Token>) -> Expr {
    if tokens.is_empty() {
        Expr::new(Vec::new())
    } else {
        Expr::new(vec![tokens])
    }
}

fn is_blank(expr: &Expr) -> bool {
    expr.lines.iter().all(|line| line.is_empty())
}
