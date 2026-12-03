#!/usr/bin/env python3
"""Gera especificações TLA+ pequenas, com `.cfg`, cujas expressões são sorteadas, para medir o
avaliador novo contra o do jar: cada par vai pelo `eval-oracle` (jar) e pelo `eval-check`
(avaliador novo), e os dumps têm de coincidir, inclusive nas mensagens de erro.

As expressões são quase todas bem tipadas (inteiros, booleanos, cadeias, conjuntos, sequências,
registros e funções), com uma pequena parte de confusões de tipo, divisões por zero e conjuntos
vazios, que exercitam os erros. A semente fixa torna a geração reproduzível.

Uso: gen_eval_specs.py <pasta de saída> <quantidade> [semente]
"""
import os
import random
import sys

INTS = [0, 1, 2, 3, 4, 5, 7, 10, -1, -2, 100, 2147483647]
SMALL = [0, 1, 2, 3, 4, 5]
STRS = ["a", "b", "c", "hello", "", "x y", "q"]
FIELDS = ["a", "b", "c"]


class Gen:
    def __init__(self, rng, safe=False):
        self.rng = rng
        self.counter = 0
        # no modo seguro as expressões não usam funções parciais (Head, Tail, CHOOSE, f[k], SubSeq,
        # divisão por não literais): quase sempre o modelo explora estados em vez de parar num erro
        self.safe = safe
        # operadores definidos pelo usuário: (nome, tipos dos parâmetros, tipo do resultado)
        self.ops = []

    # --- tipos -------------------------------------------------------------------------------
    def rand_type(self, depth=0):
        r = self.rng.random()
        if depth >= 2 or r < 0.35:
            return self.rng.choice([("int",), ("int",), ("bool",), ("str",)])
        if r < 0.55:
            return ("set", self.rand_type(depth + 1))
        if r < 0.70:
            return ("seq", self.rand_type(depth + 1))
        if r < 0.85:
            fields = tuple((name, self.rand_type(depth + 1)) for name in self.rng.sample(FIELDS, self.rng.randint(1, 3)))
            return ("rec", tuple(sorted(fields)))
        return ("fcn", self.rand_type(depth + 1))

    def fresh(self, base="v"):
        self.counter += 1
        return f"{base}{self.counter}"

    # --- expressões --------------------------------------------------------------------------
    def vars_of(self, scope, ty):
        return [name for name, t in scope.items() if t == ty]

    def gen(self, ty, depth, scope):
        kind = ty[0]
        rng = self.rng
        candidates = self.vars_of(scope, ty)
        if candidates and (depth <= 0 or rng.random() < 0.25):
            return rng.choice(candidates)
        if depth <= 0:
            return self.leaf(ty, scope)
        roll = rng.random()
        callable_ops = [op for op in self.ops if op[2] == ty]
        if callable_ops and roll < 0.08:
            name, params, _ = rng.choice(callable_ops)
            args = ", ".join(self.gen(t, depth - 1, scope) for t in params)
            return f"{name}({args})"
        if roll >= 0.08 and roll < 0.11:
            return f"Print(\"m{rng.randint(0, 3)}\", {self.gen(ty, depth - 1, scope)})"
        if roll < 0.10:
            return f"(IF {self.gen(('bool',), depth - 1, scope)} THEN {self.gen(ty, depth - 1, scope)} ELSE {self.gen(ty, depth - 1, scope)})"
        if roll < 0.15:
            name = self.fresh()
            vt = self.rand_type(1)
            value = self.gen(vt, depth - 1, scope)
            body = self.gen(ty, depth - 1, {**scope, name: vt})
            return f"(LET {name} == {value} IN {body})"
        if roll < 0.19:
            return f"(CASE {self.gen(('bool',), depth - 1, scope)} -> {self.gen(ty, depth - 1, scope)} [] OTHER -> {self.gen(ty, depth - 1, scope)})"
        return getattr(self, "gen_" + kind)(ty, depth, scope)

    def leaf(self, ty, scope):
        rng = self.rng
        kind = ty[0]
        if kind == "int":
            value = rng.choice(INTS if rng.random() < 0.2 else SMALL)
            return str(value) if value >= 0 else f"({value})"
        if kind == "bool":
            return rng.choice(["TRUE", "FALSE"])
        if kind == "str":
            return '"' + rng.choice(STRS) + '"'
        if kind == "set":
            items = [self.leaf(ty[1], scope) for _ in range(rng.randint(0, 3))]
            return "{" + ", ".join(items) + "}"
        if kind == "seq":
            items = [self.leaf(ty[1], scope) for _ in range(rng.randint(0, 3))]
            return "<<" + ", ".join(items) + ">>"
        if kind == "rec":
            return "[" + ", ".join(f"{n} |-> {self.leaf(t, scope)}" for n, t in ty[1]) + "]"
        if kind == "fcn":
            return f"[{self.fresh('i')} \\in 1..{rng.randint(0, 3)} |-> {self.leaf(ty[1], scope)}]"
        raise ValueError(ty)

    def gen_int(self, ty, depth, scope):
        rng = self.rng
        a = lambda: self.gen(("int",), depth - 1, scope)
        roll = rng.random()
        if self.safe:
            if roll < 0.55:
                return f"({a()} {rng.choice(['+', '+', '-', '*'])} {a()})"
            if roll < 0.62:
                return f"(-{a()})"
            if roll < 0.72:
                return f"Cardinality({self.gen(('set', self.rand_type(2)), depth - 1, scope)})"
            if roll < 0.80:
                return f"Len({self.gen(('seq', self.rand_type(2)), depth - 1, scope)})"
            if roll < 0.92:
                names = [n for n, t in scope.items() if t[0] == "rec" and any(f == ("int",) for _, f in t[1])]
                if names:
                    name = rng.choice(names)
                    field = rng.choice([n for n, f in scope[name][1] if f == ("int",)])
                    return f"{name}.{field}"
            return self.leaf(ty, scope)
        if roll < 0.35:
            op = rng.choice(["+", "+", "-", "*", "\\div", "%", "^"])
            if op == "^":
                return f"({a()} ^ {rng.randint(0, 4)})"
            return f"({a()} {op} {a()})"
        if roll < 0.42:
            return f"(-{a()})"
        if roll < 0.52:
            return f"Cardinality({self.gen(('set', self.rand_type(2)), depth - 1, scope)})"
        if roll < 0.60:
            return f"Len({self.gen(('seq', self.rand_type(2)), depth - 1, scope)})"
        if roll < 0.68:
            s = self.gen(("set", ("int",)), depth - 1, scope)
            name = self.fresh()
            return f"(CHOOSE {name} \\in {s} : {self.gen(('bool',), depth - 1, {**scope, name: ('int',)})})"
        if roll < 0.74:
            return f"Head({self.gen(('seq', ('int',)), depth - 1, scope)})"
        if roll < 0.82:
            return f"({self.gen(('fcn', ('int',)), depth - 1, scope)}[{self.gen(('int',), depth - 1, scope)}])"
        if roll < 0.90:
            names = [n for n, t in scope.items() if t[0] == "rec" and any(f == ("int",) for _, f in t[1])]
            if names:
                name = rng.choice(names)
                field = rng.choice([n for n, f in scope[name][1] if f == ("int",)])
                return f"{name}.{field}"
        if roll < 0.95:
            return f"(({self.gen(('seq', ('int',)), depth - 1, scope)})[{self.gen(('int',), depth - 1, scope)}])"
        return self.leaf(ty, scope)

    def gen_bool(self, ty, depth, scope):
        rng = self.rng
        b = lambda: self.gen(("bool",), depth - 1, scope)
        roll = rng.random()
        if roll < 0.20:
            op = rng.choice(["<", ">", "<=", ">="])
            return f"({self.gen(('int',), depth - 1, scope)} {op} {self.gen(('int',), depth - 1, scope)})"
        if roll < 0.35:
            t = self.rand_type(1)
            op = rng.choice(["=", "#"])
            other = t if (self.safe or rng.random() < 0.95) else self.rand_type(1)
            return f"({self.gen(t, depth - 1, scope)} {op} {self.gen(other, depth - 1, scope)})"
        if roll < 0.50:
            t = self.rand_type(1)
            return f"({self.gen(t, depth - 1, scope)} \\in {self.gen(('set', t), depth - 1, scope)})"
        if roll < 0.60:
            t = self.rand_type(2)
            op = rng.choice(["\\subseteq", "\\subseteq"])
            return f"({self.gen(('set', t), depth - 1, scope)} {op} {self.gen(('set', t), depth - 1, scope)})"
        if roll < 0.75:
            op = rng.choice(["/\\", "\\/", "=>", "<=>"])
            return f"({b()} {op} {b()})"
        if roll < 0.80:
            return f"(~{b()})"
        if roll < 0.86:
            kind = rng.choice(["int", "str", "bool", "seq"])
            if kind == "int":
                return f"({self.gen(('int',), depth - 1, scope)} \\in {rng.choice(['Nat', 'Int'])})"
            if kind == "str":
                return f"({self.gen(('str',), depth - 1, scope)} \\in STRING)"
            if kind == "bool":
                return f"({self.gen(('bool',), depth - 1, scope)} \\in BOOLEAN)"
            return f"({self.gen(('seq', ('int',)), depth - 1, scope)} \\in Seq({self.gen(('set', ('int',)), depth - 1, scope)}))"
        if roll < 0.92:
            q = rng.choice(["\\A", "\\E"])
            t = rng.choice([("int",), ("int",), ("str",)])
            name = self.fresh()
            return f"({q} {name} \\in {self.gen(('set', t), depth - 1, scope)} : {self.gen(('bool',), depth - 1, {**scope, name: t})})"
        return self.leaf(ty, scope)

    def gen_str(self, ty, depth, scope):
        rng = self.rng
        roll = rng.random()
        if roll < 0.25:
            return f"({self.gen(('str',), depth - 1, scope)} \\o {self.gen(('str',), depth - 1, scope)})"
        if roll < 0.40:
            return f"ToString({self.gen(self.rand_type(1), depth - 1, scope)})"
        return self.leaf(ty, scope)

    def gen_set(self, ty, depth, scope):
        rng = self.rng
        inner = ty[1]
        roll = rng.random()
        a = lambda: self.gen(ty, depth - 1, scope)
        if roll < 0.25:
            items = [self.gen(inner, depth - 1, scope) for _ in range(rng.randint(0, 4))]
            return "{" + ", ".join(items) + "}"
        if roll < 0.40:
            op = rng.choice(["\\cup", "\\cap", "\\"])
            return f"({a()} {op} {a()})"
        if roll < 0.55:
            name = self.fresh()
            return f"{{{name} \\in {a()} : {self.gen(('bool',), depth - 1, {**scope, name: inner})}}}"
        if roll < 0.65:
            t = self.rand_type(2)
            name = self.fresh()
            return f"{{{self.gen(inner, depth - 1, {**scope, name: t})} : {name} \\in {self.gen(('set', t), depth - 1, scope)}}}"
        if roll < 0.72 and inner == ("int",):
            # só limites pequenos: um intervalo de 2^31 elementos esgota a memória de quem o enumera
            return f"({rng.choice(SMALL)}..{rng.choice(SMALL)})"
        if roll < 0.78:
            return f"UNION {self.gen(('set', ty), depth - 1, scope)}"
        if roll < 0.84 and inner[0] == "set":
            return f"SUBSET {self.leaf(inner, scope)}"
        if roll < 0.88 and inner[0] == "fcn":
            domain = "{" + ", ".join(str(i) for i in range(1, rng.randint(1, 3))) + "}"
            return f"[{domain} -> {self.leaf(('set', inner[1]), scope)}]"
        if roll < 0.92 and inner[0] == "rec":
            return "[" + ", ".join(f"{n}: {self.leaf(('set', t), scope)}" for n, t in inner[1]) + "]"
        if roll < 0.96:
            return f"DOMAIN {self.gen(('fcn', self.rand_type(2)), depth - 1, scope)}" if inner == ("int",) else self.leaf(ty, scope)
        return self.leaf(ty, scope)

    def gen_seq(self, ty, depth, scope):
        rng = self.rng
        inner = ty[1]
        roll = rng.random()
        a = lambda: self.gen(ty, depth - 1, scope)
        if roll < 0.30:
            items = [self.gen(inner, depth - 1, scope) for _ in range(rng.randint(0, 3))]
            return "<<" + ", ".join(items) + ">>"
        if roll < 0.45:
            return f"Append({a()}, {self.gen(inner, depth - 1, scope)})"
        if roll < 0.55:
            return f"Tail(Append({a()}, {self.gen(inner, depth - 1, scope)}))" if self.safe else f"Tail({a()})"
        if roll < 0.70:
            return f"({a()} \\o {a()})"
        if roll < 0.74 and inner == ("int",):
            name = self.fresh("q")
            return f"SelectSeq({a()}, LAMBDA {name}: {self.gen(('bool',), depth - 1, {**scope, name: ('int',)})})"
        if roll < 0.80 and not self.safe:
            return f"SubSeq({a()}, {self.gen(('int',), depth - 1, scope)}, {self.gen(('int',), depth - 1, scope)})"
        return self.leaf(ty, scope)

    def gen_rec(self, ty, depth, scope):
        rng = self.rng
        roll = rng.random()
        if roll < 0.55:
            return "[" + ", ".join(f"{n} |-> {self.gen(t, depth - 1, scope)}" for n, t in ty[1]) + "]"
        if roll < 0.90:
            name, t = rng.choice(ty[1])
            return f"[{self.gen(ty, depth - 1, scope)} EXCEPT !.{name} = {self.gen(t, depth - 1, scope)}]"
        return self.leaf(ty, scope)

    def gen_fcn(self, ty, depth, scope):
        rng = self.rng
        inner = ty[1]
        roll = rng.random()
        if roll < 0.45:
            name = self.fresh("i")
            return f"[{name} \\in 1..{rng.randint(0, 3)} |-> {self.gen(inner, depth - 1, {**scope, name: ('int',)})}]"
        if roll < 0.75 and not self.safe:
            return f"[{self.gen(ty, depth - 1, scope)} EXCEPT ![{self.gen(('int',), depth - 1, scope)}] = {self.gen(inner, depth - 1, scope)}]"
        if roll < 0.85:
            return f"({self.gen(ty, depth - 1, scope)} @@ {self.gen(('int',), depth - 1, scope)} :> {self.gen(inner, depth - 1, scope)})"
        return self.leaf(ty, scope)


def type_text(ty):
    return str(ty)


def generate(rng, index):
    g = Gen(rng, safe=rng.random() < 0.7)
    variables = []
    for name in rng.sample(["x", "y", "z"], rng.randint(1, 3)):
        variables.append((name, g.rand_type()))
    scope = dict(variables)
    depth = rng.randint(1, 3)
    definitions = []
    for k in range(rng.choice([0, 0, 1, 2])):
        params = [(g.fresh("p"), g.rand_type(1)) for _ in range(rng.randint(1, 2))]
        result = g.rand_type(1)
        body = g.gen(result, 2, dict(params))
        name = f"Op{k + 1}"
        definitions.append(f"{name}({', '.join(n for n, _ in params)}) == {body}")
        g.ops.append((name, [t for _, t in params], result))
    init = [f"{name} = {g.gen(ty, depth, {})}" for name, ty in variables]
    actions = []
    for _ in range(rng.randint(1, 3)):
        parts = []
        local = dict(scope)
        witness = None
        if rng.random() < 0.15:
            witness = g.fresh("w")
            local[witness] = ("int",)
        for name, ty in variables:
            roll = rng.random()
            if roll < 0.12:
                parts.append(f"{name}' = {name}")
            elif roll < 0.20:
                parts.append(f"UNCHANGED {name}")
            elif roll < 0.30:
                parts.append(f"{name}' \\in {g.gen(('set', ty), depth, local)}")
            else:
                parts.append(f"{name}' = {g.gen(ty, depth, local)}")
        guard = g.gen(("bool",), 2, local) if rng.random() < 0.6 else None
        body = " /\\ ".join(parts)
        action = f"({guard} /\\ {body})" if guard else f"({body})"
        if witness:
            action = f"(\\E {witness} \\in {{{', '.join(str(v) for v in rng.sample(SMALL, rng.randint(1, 3)))}}} : {action})"
        actions.append(action)
    # uma invariante sem variável é constante e o TLC a pré-avalia; se vale FALSE, recusa o modelo
    first = variables[0][0]
    invariants = [f"({first} = {first}) /\\ {g.gen(('bool',), 2, scope)}" for _ in range(rng.randint(0, 2))]
    if rng.random() < 0.15:
        invariants.append("(ENABLED Next) \\/ TRUE")
    bounds = []
    for name, ty in variables:
        if ty == ("int",):
            bounds.append(f"({name} < 1000 /\\ {name} > -1000)")
        elif ty == ("str",):
            bounds.append(f"Len({name}) < 6")
        elif ty[0] == "seq":
            bounds.append(f"Len({name}) < 5")
        elif ty[0] == "set":
            bounds.append(f"Cardinality({name}) < 6")
        elif ty[0] == "fcn":
            bounds.append(f"Cardinality(DOMAIN {name}) < 5")
    name = f"E{index:05d}"
    lines = [f"---- MODULE {name} ----", "EXTENDS Integers, Sequences, FiniteSets, TLC", ""]
    lines.append("VARIABLES " + ", ".join(n for n, _ in variables))
    lines.append("")
    for definition in definitions:
        lines.append(definition)
        lines.append("")
    lines.append("Init == " + " /\\ ".join(init))
    lines.append("")
    lines.append("Next == " + " \\/ ".join(actions))
    for i, inv in enumerate(invariants):
        lines.append("")
        lines.append(f"Inv{i} == {inv}")
    # A restrição de estado impede que cadeias, sequências e conjuntos cresçam sem limite
    # (um `y \o y` por passo dobra o tamanho e esgota a memória das duas implementações).
    lines += ["", "Bound == " + (" /\\ ".join(bounds) if bounds else "TRUE"), "", "===="]
    use_spec = rng.random() < 0.3
    if use_spec:
        # a especificação temporal: `Spec == Init /\ [][Next]_vars`, que o TLC decompõe
        lines.insert(lines.index("===="), "vars == <<" + ", ".join(n for n, _ in variables) + ">>\n\nSpec == Init /\\ [][Next]_vars\n")
        cfg = ["SPECIFICATION Spec", "CONSTRAINT Bound"]
    else:
        cfg = ["INIT Init", "NEXT Next", "CONSTRAINT Bound"]
    for i in range(len(invariants)):
        cfg.append(f"INVARIANT Inv{i}")
    return name, "\n".join(lines) + "\n", "\n".join(cfg) + "\n"


def main():
    out, count = sys.argv[1], int(sys.argv[2])
    seed = int(sys.argv[3]) if len(sys.argv) > 3 else 1
    os.makedirs(out, exist_ok=True)
    for index in range(count):
        rng = random.Random(f"eval-{seed}-{index}")
        name, tla, cfg = generate(rng, index)
        with open(os.path.join(out, name + ".tla"), "w", encoding="utf-8") as handle:
            handle.write(tla)
        with open(os.path.join(out, name + ".cfg"), "w", encoding="utf-8") as handle:
            handle.write(cfg)
    print(f"{count} especificações em {out}")


if __name__ == "__main__":
    main()
