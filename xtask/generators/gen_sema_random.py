#!/usr/bin/env python3
"""Gera módulos aleatórios, ricos em formas de definição e em seletores (`A!1!@`, `I(x)!op`,
`T!<1>2`), para medir a análise semântica nova contra o jar nos caminhos que o corpus quase não
alcança. A semente fixa torna a geração reproduzível.

Uso: gen_sema_random.py <pasta de saída> <quantidade> [semente]
"""
import os
import random
import sys

HELPER = (
    "---- MODULE Lib ----\nEXTENDS Naturals\nCONSTANT K\nCONSTANT F(_)\nVARIABLE v\n"
    "op(a) == a + K\nval == v\npair(a, b) == <<a, b>>\nhigher(G(_), a) == G(a)\n"
    "THEOREM LT == K = K\nASSUME LA == K = K\n====\n"
)

# (nome, texto): definições de topo; `{n}` vira o nome.
DEFS = [
    "{n} == 1",
    "{n}(a) == a",
    "{n}(a, b) == a + b",
    "{n} == 1 + 2 * 3",
    "{n}(a) == a + 1",
    "{n} == <<1, 2, 3>>",
    "{n} == {{1, 2}}",
    "{n} == [x |-> 1, y |-> 2]",
    "{n} == [x : {{1}}, y : {{2}}]",
    "{n} == [x \\in {{1, 2}} |-> x]",
    "{n}(f) == [f EXCEPT ![1] = 2, ![2] = @ + 1]",
    "{n} == IF TRUE THEN 1 ELSE 2",
    "{n} == CASE TRUE -> 1 [] FALSE -> 2",
    "{n} == CASE TRUE -> 1 [] OTHER -> 2",
    "{n} == LET a == 1 b(c) == c IN a + b(2)",
    "{n} == LET a == 1 IN LET b == a IN b",
    "{n} == \\E x \\in {{1}} : x = 1",
    "{n} == \\A x \\in {{1}}, y \\in {{2}} : x = y",
    "{n} == \\E x : x = 1",
    "{n} == CHOOSE x \\in {{1}} : TRUE",
    "{n} == {{x \\in {{1}} : x = 1}}",
    "{n} == {{x + 1 : x \\in {{1}}}}",
    "{n} == /\\ 1 = 1\n     /\\ 2 = 2",
    "{n} == lab :: 1 + 2",
    "{n}(a) == lab(a) :: a",
    "{n} == l1 :: l2 :: 3",
    "{n}(g(_)) == g(1)",
    "{n} == v' = v + 1",
    "{n} == [][v' = v]_v",
    "{n} == WF_v(v' = v)",
    "{n} == ENABLED (v' = v)",
    "{n} == UNCHANGED <<v>>",
    "{n} == THEOREM_PLACEHOLDER",
    "{n} == DOMAIN [x \\in {{1}} |-> x]",
    "{n} == [a \\in {{1}} |-> [b \\in {{2}} |-> a + b]]",
    "{n} == <<1, 2>>[1]",
    "{n} == (1 + 2) * (3 + 4)",
    "{n} == Len(<<1>>) + Cardinality({{1}})",
    "{n} == I(1)!op(2)",
    "{n}(p) == J(p)!op(p)",
    "{n} == J2!val",
    "{n}(a) == a'",
    "RECURSIVE {n}(_)\n{n}(a) == IF a = 0 THEN 0 ELSE {n}(a - 1)",
    "{n}[x \\in {{1, 2}}] == x",
    "{n} == \\EE x : []x",
    "{n} == WF_v(TRUE) /\\ SF_v(TRUE)",
    "{n} == [{{1}} -> {{2}}]",
    "{n} == {{1}} \\X {{2}}",
]

TOPS = [
    "THEOREM {t} == ASSUME NEW x, x = 1 PROVE x = 1",
    "THEOREM {t} == {a}",
    "THEOREM {t} == TRUE\n<1>1. {a} OBVIOUS\n<1>2. QED BY <1>1",
    "THEOREM {t} == ASSUME TRUE, lab2 :: FALSE PROVE TRUE",
    "THEOREM {t} == TRUE\n<1> SUFFICES ASSUME NEW zz PROVE zz = zz OBVIOUS\n<1> QED",
    "THEOREM {t} == TRUE\n<1>a. PICK zz : TRUE OBVIOUS\n<1>b. TAKE yy\n<1>c. HAVE TRUE\n<1> QED BY <1>a",
    "THEOREM {t} == TRUE\n<1> DEFINE dd == 1\n<1> QED BY DEF dd",
    "ASSUME {t} == {a} = {a}",
]

# Só as partes de seletor que o parser aceita (medido contra o jar): um número ou `@`, `<<`, `>>` e `:`
# nunca levam argumentos; um nome pode levar.
SELECTORS = [
    "1", "2", "3", "@", "<<", ">>", ":", "lab", "lab2", "l1", "l2", "a", "b", "c", "op", "val", "zz",
    "x", "(1)", "(1, 2)", "lab(1)", "op(1)", "op(1, 2)", "lab(1, 2)", "a(1)",
]


def chain(rng):
    return "".join("!" + rng.choice(SELECTORS) for _ in range(rng.randint(1, 4)))


def module(rng, name):
    parts = ["---- MODULE " + name + " ----", "EXTENDS Naturals, Sequences, FiniteSets, Lib"]
    parts.append("VARIABLE v")
    parts.append("I(p) == INSTANCE Lib WITH K <- p, v <- v, F <- LAMBDA q : q")
    parts.append("J(p) == INSTANCE Lib WITH K <- p, v <- v, F <- LAMBDA q : q")
    parts.append("J2 == INSTANCE Lib WITH K <- 1, v <- v, F <- LAMBDA q : q")
    names = []
    for i in range(rng.randint(3, 9)):
        template = rng.choice(DEFS)
        if "THEOREM_PLACEHOLDER" in template or "I(" in template and False:
            template = "{n} == 1"
        n = "d%d" % i
        names.append(n)
        parts.append(template.format(n=n))
    for i in range(rng.randint(1, 4)):
        parts.append(rng.choice(TOPS).format(t="T%d" % i, a=rng.choice(names)))
    for i in range(rng.randint(1, 3)):
        target = rng.choice(names + ["T0", "T1", "I", "J", "J2", "lab", "Lib", "LT", "LA", "Nat", "Len"])
        shape = rng.random()
        if shape < 0.5:
            parts.append("u%d == %s%s" % (i, target, chain(rng)))
        elif shape < 0.7:
            parts.append("u%d == %s%s%s" % (i, target, rng.choice(["(1)", "(1, 2)", "(d0)"]), chain(rng)))
        elif shape < 0.8:
            parts.append("THEOREM U%d == TRUE BY %s%s" % (i, target, chain(rng)))
        elif shape < 0.9:
            parts.append("THEOREM U%d == TRUE BY DEF %s%s" % (i, target, chain(rng)))
        else:
            parts.append("u%d == %s(%s%s)" % (i, rng.choice(names), target, chain(rng)))
    return "\n".join(parts) + "\n====\n"


def main():
    out, count = sys.argv[1], int(sys.argv[2])
    seed = int(sys.argv[3]) if len(sys.argv) > 3 else 1
    rng = random.Random(seed)
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, "Lib.tla"), "w", encoding="utf-8") as handle:
        handle.write(HELPER)
    for number in range(count):
        name = "R%05d" % number
        with open(os.path.join(out, name + ".tla"), "w", encoding="utf-8") as handle:
            handle.write(module(rng, name))
    print(f"{count} módulos em {out}")


if __name__ == "__main__":
    main()
