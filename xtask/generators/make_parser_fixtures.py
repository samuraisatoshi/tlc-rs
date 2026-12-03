#!/usr/bin/env python3
"""Gera as fixtures de borda do parser em <pasta>: cada arquivo exercita uma construção ou um erro.

Os arquivos gerados são versionados (xtask/parser-fixtures) junto com os dumps do jar pinado, e o
teste do xtask confere o parser novo contra eles sem Java. Uso: make_parser_fixtures.py <pasta>
"""
import os
import sys

H = "---- MODULE M ----\n"
E = "\n====\n"


def module(body, extends=""):
    return H + (f"EXTENDS {extends}\n" if extends else "") + body + E


FIXTURES = {
    # estrutura do módulo
    "empty": "",
    "header-only": "---- MODULE M ----",
    "header-end": module(""),
    "no-end": H + "VARIABLE x\n",
    "no-name": "---- MODULE ----\nx == 1" + E,
    "text-before": "junk\n" + module("x == 1"),
    "text-after": module("x == 1") + "tail ; \" (* ignored\n",
    "pragma": "--->12 ab ---- MODULE M ----\nx == 1" + E,
    "two-modules": module("x == 1") + module("y == 2"),
    "nested-module": H + "---- MODULE N ----\ny == 2\n====\nx == N!y\n" + E,
    "nested-two-levels": H + "---- MODULE A ----\n---- MODULE B ----\nz == 1\n====\n====\nx == 1" + E,
    "extends-many": module("x == 1", "Naturals, Sequences, FiniteSets"),
    "extends-keyword-name": module("x == 1", "ACTION"),
    "extends-missing": H + "EXTENDS\nx == 1" + E,
    "extends-trailing-comma": H + "EXTENDS A,\nx == 1" + E,
    # declarações
    "variables": module("VARIABLE x, y\nVARIABLES z"),
    "variable-missing": module("VARIABLE"),
    "constants": module("CONSTANT N, M\nCONSTANTS K"),
    "constant-operators": module("CONSTANT F(_, _), G(_)\nCONSTANT _ + _, -. _, _ ^+, _ ! _"),
    "constant-bad-arity": module("CONSTANT F(_, a)"),
    "recursive": module("RECURSIVE F(_), G(_, _)\nF(a) == a\nG(a, b) == a"),
    "assume": module("ASSUME TRUE\nASSUME Name == 1 = 1"),
    "assume-prove": module("ASSUME NEW x, x > 1 PROVE x > 0"),
    "theorem": module("THEOREM T == TRUE\nTHEOREM TRUE OBVIOUS\nLEMMA 1 = 1\nPROPOSITION 2 = 2\nCOROLLARY 3 = 3"),
    "theorem-assume-prove": module("THEOREM ASSUME NEW CONSTANT x, STATE s PROVE x = x"),
    "instance": module("INSTANCE N\nLOCAL INSTANCE P WITH a <- 1, b <- 2"),
    "instance-definition": module("I(x) == INSTANCE N WITH a <- x\nJ == INSTANCE N"),
    "instance-lambda": module("INSTANCE N WITH f <- LAMBDA a, b : a + b"),
    "instance-operator-symbol": module("INSTANCE N WITH + <- \\o, -. <- -"),
    "instance-bad": module("INSTANCE N WITH a 1"),
    "definition-forms": module("f == 1\nf(a, b) == a + b\nf[x \\in S] == x\na (+) b == a\n-. a == a\na ^+ == a\nLOCAL g == 2"),
    "definition-function-tuple": module("f[<<x, y>> \\in S, z \\in T] == x"),
    "definition-no-body": module("f ==\n"),
    "definition-infix-error": module("a + == 1"),
    # expressões
    "if-case-let": module("x == IF a THEN b ELSE c\ny == CASE p -> 1 [] q -> 2 [] OTHER -> 3\nz == LET d == 1 IN d"),
    "case-bad": module("y == CASE p -> 1 [] OTHER 3"),
    "let-nested": module("z == LET a == 1 b(x) == x f[y \\in S] == y IN a + b(1)"),
    "choose": module("x == CHOOSE y : y > 0\nz == CHOOSE <<a, b>> \\in S : a = b"),
    "quantifiers": module("x == \\E a, b \\in S, c \\in T : a /\\ b\ny == \\A d : d\nz == \\EE e : e\nw == \\AA f : f"),
    "junctions": module("x == /\\ a\n     /\\ b\n     /\\ \\/ c\n        \\/ d"),
    "junction-bad-indent": module("x == /\\ a\n  /\\ b\n   /\\ c"),
    "junction-nested-expr": module("x == /\\ a = 1\n     /\\ b = [c |-> 2,\n  d |-> 3]"),
    "temporal": module("x == []<>a /\\ <>[]b /\\ a ~> b\ny == [][A]_v /\\ <><<A>>_v\nz == WF_v(A) /\\ SF_<<v, w>>(B)"),
    "fairness-bad": module("x == WF_v + 1"),
    "fairness-complex": module("x == WF_(a + b)(A)"),
    "except": module("x == [f EXCEPT ![1] = 2, !.a = 3, ![1][2].b = @ + 1]"),
    "except-at-field": module("x == [f EXCEPT !.@ = 1]"),
    "records-sets": module("x == [a |-> 1, b |-> 2]\ny == [a : S, b : T]\nz == [S -> T]\nw == {1, 2, 3}"),
    "set-filter": module("x == {y \\in S : y > 0}\nz == {<<a, b>> \\in S \\X T : a = b}\nw == {f(y) : y \\in S, z \\in T}"),
    "set-filter-bad": module("x == {a \\in b : c \\in d}"),
    "tuples-actions": module("x == <<1, 2, 3>>\ny == <<A>>_v\nz == [A]_<<v, w>>"),
    "times": module("x == S \\X T \\X U\ny == a \\times b"),
    "times-infix-error": module("x == a \\X b \\X c \\X"),
    "operators-mix": module("x == -a + b * c - d ^ 2 /\\ ~e \\/ f => g <=> h"),
    "operators-prefix-postfix": module("x == ENABLED A /\\ UNCHANGED <<a, b>> /\\ a' /\\ b^+ /\\ SUBSET S /\\ UNION T /\\ DOMAIN f"),
    "operator-conflict": module("x == a = b = c"),
    "operator-conflict-infix": module("x == a => b => c"),
    "operator-missing-operand": module("x == a /\\"),
    "two-expressions": module("x == a b"),
    "bangs": module("x == A!B!C\ny == A(1)!B(2)!C\nz == A!B(1)[2]"),
    "bang-struct": module("x == A!<<1>>\ny == A!:\nz == A!@"),
    "labels": module("x == lab :: a /\\ b\ny == l2(a, b) :: c"),
    "label-bad": module("x == 1 :: a"),
    "function-application": module("x == f[1][2] /\\ g[a, b]"),
    "strings-numbers": module('x == "a\\nb" /\\ 3.14 /\\ \\b101 /\\ \\hFF /\\ 007'),
    "at-sign": module("x == @"),
    "keyword-field-names": module("x == [IF |-> 1, THEN |-> 2].ELSE"),
    "dot-fields": module("x == a.b.c /\\ r.CHOOSE"),
    # provas
    "proof-simple": module("THEOREM T == TRUE\nPROOF OBVIOUS"),
    "proof-steps": module("THEOREM T == TRUE\n<1>1. TRUE OBVIOUS\n<1>2. QED BY <1>1"),
    "proof-nested": module("THEOREM T == TRUE\n<1>1. TRUE\n  <2>1. TRUE OBVIOUS\n  <2>2. QED BY <2>1\n<1>2. QED BY <1>1"),
    "proof-step-kinds": module("THEOREM T == \\A x : TRUE\n<1> SUFFICES ASSUME NEW y PROVE TRUE OBVIOUS\n<1>a. TAKE z \\in S\n<1>b. PICK w : TRUE OBVIOUS\n<1>c. WITNESS 1 \\in S\n<1>d. CASE p OBVIOUS\n<1>e. HAVE TRUE\n<1>f. DEFINE k == 1\n<1>g. QED OBVIOUS"),
    "proof-use-hide": module("THEOREM T == TRUE\n<1> USE A, B DEF C, D\n<1> HIDE E\n<1> USE ONLY F\n<1> QED OBVIOUS"),
    "proof-by": module("THEOREM T == TRUE\nBY A, B DEF C"),
    "proof-by-top": module("THEOREM T == TRUE\nPROOF BY ONLY A DEF B, C"),
    "proof-level-star-plus": module("THEOREM T == TRUE\n<*>1. TRUE\n  <+>1. TRUE OBVIOUS\n  <+>2. QED OBVIOUS\n<*>2. QED OBVIOUS"),
    "proof-bad-level": module("THEOREM T == TRUE\n<1>1. TRUE\n<3>1. TRUE OBVIOUS"),
    "proof-step-number-huge": module("THEOREM T == TRUE\n<99999999999>1. TRUE OBVIOUS"),
    "proof-step-number-in-expr": module("THEOREM T == TRUE\n<1>1. TRUE OBVIOUS\n<1>2. QED BY <1>1, <1>2"),
    "proof-step-outside": module("x == <1>1"),
    "proof-plus-in-expr": module("THEOREM T == TRUE\n<1>1. <+>2\n<1>2. QED OBVIOUS"),
    "proof-omitted": module("THEOREM T == TRUE OMITTED"),
    "proof-deep": module("THEOREM T == TRUE\n" + "".join(f"{'  ' * i}<{i + 1}>1. TRUE\n" for i in range(105)) + "OBVIOUS"),
    "qed-no-proof": module("<1>1. QED"),
    # erros léxicos e de sintaxe
    "lexical-semicolon": module("x == ;"),
    "lexical-eof-comment": H + "x == 1\n(* aberto\n  ainda aberto",
    "lexical-eof-comment-one-line": H + "x == (* aberto",
    "lexical-eof-string": H + 'x == "aberto',
    "lexical-backquote": module("x == `y"),
    "syntax-unbalanced-paren": module("x == (a + b"),
    "syntax-unbalanced-bracket": module("x == [a |-> 1"),
    "syntax-missing-def": module("x 1"),
    "syntax-early-end": H + "x == 1 +\n====\n",
    "syntax-stray-end-bracket": module("x == a ]"),
    "syntax-lone-operator": module("+"),
    "syntax-lone-keyword": module("THEN"),
    "syntax-else-without-if": module("x == 1 ELSE 2"),
    "syntax-let-without-in": module("x == LET a == 1 a"),
    "syntax-lookahead-two": module("INSTANCE\nx == 1"),
    "syntax-after-eof-token": H + "x == a \\in",
    # comentários e texto
    "comments-all-kinds": module("(* a *) x (*. b *) == \\* c\n1 (* d (* e *) f *) + (* g *) 2"),
    "comments-nested-leak": module("(* a (* b *) c *) x == 1 (* h (* i (* j *) k *) l *)"),
    "comments-before-tokens": module("\\* um\n\\* dois\n(* três *) VARIABLE x \\* fim\n(* quatro *)"),
    "comments-in-junction": module("x == /\\ a (* c *)\n     /\\ b \\* d\n     /\\ c"),
    "bom": "﻿" + module("x == 1"),
    "crlf": "---- MODULE M ----\r\nx == 1\r\ny == /\\ a\r\n     /\\ b\r\n====\r\n",
    "tabs": "---- MODULE M ----\n\tx\t==\t1\n\t\ty == /\\\ta\n\t\t\t/\\\tb\n====\n",
    "non-ascii": module('\\* ação é útil 𝕏\nx == "ação" (* é *)'),
    "long-expression": module("x == " + " + ".join(str(i) for i in range(400))),
    "deep-parens": module("x == " + "(" * 300 + "1" + ")" * 300),
}


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for name, text in FIXTURES.items():
        with open(os.path.join(out, name + ".tla"), "w", encoding="utf-8", newline="") as handle:
            handle.write(text)
    print(f"fixtures: {len(FIXTURES)}")


if __name__ == "__main__":
    main()
