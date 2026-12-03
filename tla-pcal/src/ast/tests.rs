use super::*;
use crate::expr::Expr;
use crate::token::{Token, BUILTIN};

fn normalize(text: &str) -> String {
    crate::normalize_ast(text)
}

fn expr(tokens: &[&str]) -> Expr {
    Expr::new(vec![tokens
        .iter()
        .map(|text| Token::new(*text, 0, BUILTIN))
        .collect()])
}

#[test]
fn a_minimal_ast_has_the_shape_of_the_jar() {
    let ast = Ast {
        kind: "uniprocess".to_string(),
        name: "T".to_string(),
        decls: vec![Decl {
            var: "x".to_string(),
            eq_or_in: "=".to_string(),
            val: expr(&["0"]),
            line: 10,
            col: 12,
        }],
        defs: Expr::new(Vec::new()),
        prcds: Vec::new(),
        procs: Vec::new(),
        body: vec![Labelled {
            label: "a".to_string(),
            line: 20,
            col: 4,
            stmts: vec![Stmt::Assignment {
                ass: vec![Assign {
                    var: "x".to_string(),
                    sub: Expr::new(Vec::new()),
                    rhs: expr(&["x", "+", "1"]),
                    line: 0,
                    col: 0,
                }],
            }],
        }],
    };
    assert_eq!(
        normalize(&ast.dump()),
        "[type|->\"uniprocess\",name|->\"T\",decls|-><<[var|->\"x\",eqOrIn|->\"=\",val|-><<\"0\">>]>>,defs|-><<>>,prcds|-><<>>,body|-><<[label|->\"a\",stmts|-><<[type|->\"assignment\",ass|-><<[lhs|->[var|->\"x\",sub|-><<>>],rhs|-><<\"x\",\"+\",\"1\">>]>>]>>]>>]"
    );
}

#[test]
fn an_empty_body_prints_empty_lists() {
    let ast = Ast {
        kind: "uniprocess".to_string(),
        name: "T".to_string(),
        decls: Vec::new(),
        defs: Expr::new(Vec::new()),
        prcds: Vec::new(),
        procs: Vec::new(),
        body: Vec::new(),
    };
    assert_eq!(
        normalize(&ast.dump()),
        "[type|->\"uniprocess\",name|->\"T\",decls|-><<>>,defs|-><<>>,prcds|-><<>>,body|-><<>>]"
    );
}
