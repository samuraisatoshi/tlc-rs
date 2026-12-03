//! Os inicializadores estáticos das classes de módulo: o que cada classe interna e registra em `TLARegistry` na primeira vez que é carregada.
//!
//! Derivado de `tlc2/module/*.java` (blocos `static`) do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use super::registry_put;

/// `Naturals`: os operadores infixos do módulo.
pub fn naturals() {
    for (java, tla) in [
        ("Plus", "+"),
        ("Minus", "-"),
        ("Times", "*"),
        ("LT", "<"),
        ("LE", "\\leq"),
        ("GT", ">"),
        ("GEQ", "\\geq"),
        ("DotDot", ".."),
        ("Divide", "\\div"),
        ("Mod", "%"),
        ("Expt", "^"),
    ] {
        registry_put(java, tla);
    }
}

/// `Integers`: os mesmos operadores de `Naturals` e a negação.
pub fn integers() {
    for (java, tla) in [
        ("Plus", "+"),
        ("Minus", "-"),
        ("Times", "*"),
        ("LT", "<"),
        ("LE", "\\leq"),
        ("GT", ">"),
        ("GEQ", "\\geq"),
        ("DotDot", ".."),
        ("Neg", "-."),
        ("Divide", "\\div"),
        ("Mod", "%"),
        ("Expt", "^"),
    ] {
        registry_put(java, tla);
    }
}

/// `Sequences`: `\o`.
pub fn sequences() {
    registry_put("Concat", "\\o");
}

/// `Bags`: `(+)`, `(-)` e `\sqsubseteq`.
pub fn bags() {
    registry_put("BagCup", "\\oplus");
    registry_put("BagDiff", "\\ominus");
    registry_put("SqSubseteq", "\\sqsubseteq");
}

/// `TLC`: os nomes de `TLCGet`/`TLCSet` se internam na ordem em que os campos estáticos são
/// declarados, e depois `:>` e `@@` entram no registro.
pub fn tlc() {
    for name in [
        "level", "duration", "queue", "distinct", "diameter", "exit", "pause",
    ] {
        tla_intern::intern(name);
    }
    super::tlc::record_start_time();
    registry_put("MakeFcn", ":>");
    registry_put("CombineFcn", "@@");
}

pub fn any_set() {}

pub fn finite_sets() {}

pub fn randomization() {}

pub fn strings() {}

pub fn transitive_closure() {}
