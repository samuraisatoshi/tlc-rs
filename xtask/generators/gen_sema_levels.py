#!/usr/bin/env python3
"""Gera módulos que instanciam um módulo com operadores e variáveis de níveis variados, para medir
as mensagens de nível de `INSTANCE` da análise semântica nova contra o jar. A semente fixa torna a
geração reproduzível.

Uso: gen_sema_levels.py <pasta de saída> <quantidade> [semente]
"""
import os
import random
import sys

HOF_DEFS = [
    "r{n} == F(C)", "r{n} == F(v)", "r{n} == F(v')", "r{n} == [][F(v)]_v", "r{n} == []F(v)",
    "r{n} == G(C, v)", "r{n} == G(F(C), C)", "r{n} == F(G(C, C))", "r{n} == LET a == F(v) IN a'",
    "r{n} == \\E x \\in {{1}} : F(x)", "r{n} == ENABLED F(v)", "r{n} == F(F(v'))", "r{n} == G(v', v)",
    "r{n} == <>F(C)", "r{n} == F(C) = C", "r{n}(H(_)) == H(F(1))", "r{n}(H(_)) == H(v')",
    "r{n}(H(_, _)) == H(C, v)", "r{n}(H(_), a) == H(a')", "r{n}(H(_)) == [][H(v)]_v",
    "r{n}(a) == F(a)", "r{n}(a) == G(a, a)", "r{n} == WF_v(F(v))", "r{n} == F(C)'", "r{n} == UNCHANGED F(v)",
]

F_SUBST = ["LAMBDA a : a", "LAMBDA a : a'", "LAMBDA a : []a", "LAMBDA a : ENABLED a", "LAMBDA a : <>a", "h1", "h2", "h3", "h4", "LAMBDA a : C2", "LAMBDA a : y"]
G_SUBST = ["LAMBDA a, b : a + b", "LAMBDA a, b : a'", "LAMBDA a, b : b'", "LAMBDA a, b : []a", "g1", "g2", "g3", "LAMBDA a, b : y", "LAMBDA a, b : <>b"]
C_SUBST = ["1", "y", "y'", "[]y", "y + 1", "C2"]
V_SUBST = ["y", "y'", "1", "[]y"]


def hof(rng, name):
    lines = [f"---- MODULE {name} ----", "EXTENDS Naturals", "CONSTANT F(_), G(_, _), C", "VARIABLE v"]
    for i in range(rng.randint(2, 6)):
        lines.append(rng.choice(HOF_DEFS).format(n=i))
    return "\n".join(lines) + "\n====\n"


def root(rng, name, hof_name):
    lines = [f"---- MODULE {name} ----", "EXTENDS Naturals", "CONSTANT C2", "VARIABLE y",
             "h1(a) == a", "h2(a) == a'", "h3(a) == []a", "h4(a) == ENABLED a",
             "g1(a, b) == a", "g2(a, b) == b'", "g3(a, b) == []a"]
    substs = [f"F <- {rng.choice(F_SUBST)}", f"G <- {rng.choice(G_SUBST)}", f"C <- {rng.choice(C_SUBST)}", f"v <- {rng.choice(V_SUBST)}"]
    rng.shuffle(substs)
    if rng.random() < 0.15:
        substs.pop(rng.randrange(len(substs)))
    with_clause = ", ".join(substs)
    form = rng.random()
    if form < 0.5:
        lines.append(f"INSTANCE {hof_name} WITH {with_clause}")
    elif form < 0.8:
        lines.append(f"I == INSTANCE {hof_name} WITH {with_clause}")
    else:
        lines.append(f"LOCAL INSTANCE {hof_name} WITH {with_clause}")
    return "\n".join(lines) + "\n====\n"


def main():
    out, count = sys.argv[1], int(sys.argv[2])
    seed = int(sys.argv[3]) if len(sys.argv) > 3 else 1
    rng = random.Random(seed)
    os.makedirs(out, exist_ok=True)
    for number in range(count):
        hof_name = "H%05d" % number
        root_name = "L%05d" % number
        with open(os.path.join(out, hof_name + ".tla"), "w", encoding="utf-8") as handle:
            handle.write(hof(rng, hof_name))
        with open(os.path.join(out, root_name + ".tla"), "w", encoding="utf-8") as handle:
            handle.write(root(rng, root_name, hof_name))
    print(f"{count} pares de módulos em {out}")


if __name__ == "__main__":
    main()
