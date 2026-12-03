#!/usr/bin/env python3
"""Gera scripts de valores (`*.vscript`, o formato de `oracle-tools/ValueDump.java`) com valores e
operações sorteados, para medir o `tla-value` contra as classes de valor do jar. A semente fixa
torna a geração reproduzível; cada script tem os seus próprios nomes, na sua própria ordem de
internação.

Três modos: `mixed` (padrão), com operações de todo tipo e um script em cada dez só de formatação de
colunas; `fp`, que pesa a impressão digital (`fp`, `hash`, `fpstate`, `fpx`) sobre os mesmos
valores sorteados; `lazy`, de `gen_value_lazy.py`, com conjuntos preguiçosos compostos; e `perm`, de
`gen_value_perm.py`, com permutações de valores de modelo. As
sequências sorteadas de cada modo não mudam quando outro muda.

Uso: gen_value_scripts.py <pasta de saída> <quantidade> [semente] [mixed|fp|lazy|perm]
"""
import os
import random
import sys

INTS = [0, 1, 2, 3, 4, 5, 7, 10, -1, -2, 100, 2147483647, -2147483648]
STRINGS = ["a", "b", "c", "x", "y", "ab", "abc", "foo", "bar", "", "A", "z1", "a b", 'q"t', "back\\slash",
           "tab\there", "nl\nhere", "cr\rhere", "ff\fhere", "Name", "WF_x", "SF_a", "_", "a_b", "é"]
MODELS = ["m1", "m2", "m3", "p_a", "p_b", "q_c", "ab", "x_", "r_xy"]
FIELDS = ["a", "b", "c", "name", "val", "x", "y", "WF_f", "f_1", "_", "é"]


class Script:
    def __init__(self, rng):
        self.rng = rng
        self.lines = []
        self.types = []  # o tipo de cada $N

    def add(self, kind, *args):
        self.lines.append("\t".join((kind,) + tuple(str(a) for a in args)))

    def new_value(self, kind, ty, *args):
        self.add(kind, *args)
        self.types.append(ty)
        return len(self.types) - 1

    def pick(self, *types):
        candidates = [i for i, t in enumerate(self.types) if not types or t in types]
        return self.rng.choice(candidates) if candidates else None

    def ref(self, i):
        return f"${i}"


def esc(text):
    return text.replace("\\", "\\\\").replace("\n", "\\n").replace("\r", "\\r").replace("\t", "\\t")


def build_pool(s):
    rng = s.rng
    for _ in range(rng.randint(3, 8)):
        choice = rng.random()
        if choice < 0.35:
            s.new_value("int", "int", rng.choice(INTS))
        elif choice < 0.7:
            s.new_value("str", "str", esc(rng.choice(STRINGS)))
        elif choice < 0.85:
            s.new_value("mv", "mv", rng.choice(MODELS))
        elif choice < 0.95:
            s.new_value("bool", "bool", rng.choice(["true", "false"]))
        else:
            s.new_value("undef", "undef")
    for _ in range(rng.randint(3, 9)):
        make_composite(s)


def elements(s, count, same_type=None):
    out = []
    ty = same_type
    for _ in range(count):
        if ty is None and s.rng.random() < 0.7 and out:
            pick = s.pick(s.types[int(out[-1][1:])])
        else:
            pick = s.pick(ty) if ty else s.pick()
        if pick is None:
            break
        out.append(s.ref(pick))
    return out


def make_composite(s):
    rng = s.rng
    kind = rng.choice(["set", "set", "interval", "tuple", "rec", "fcn", "fcn", "fcni"])
    if kind == "set":
        same = rng.choice([None, "int", "str", "mv"])
        elems = elements(s, rng.randint(0, 6), same)
        s.new_value(rng.choice(["set", "set", "setn"]), "set", *elems)
    elif kind == "interval":
        low = rng.choice([1, 0, -2, 3, 5])
        s.new_value("interval", "interval", low, low + rng.choice([-2, -1, 0, 1, 3, 6]))
    elif kind == "tuple":
        s.new_value("tuple", "tuple", *elements(s, rng.randint(0, 4)))
    elif kind == "rec":
        names = rng.sample(FIELDS, rng.randint(0, 4))
        if names and rng.random() < 0.08:
            names.append(names[0])
        args = []
        for name in names:
            pick = s.pick()
            if pick is None:
                break
            args += [esc(name), s.ref(pick)]
        s.new_value(rng.choice(["rec", "rec", "recn"]), "rec", *args)
    elif kind == "fcn":
        count = rng.randint(0, 4)
        same = rng.choice([None, "int", "str", "mv"])
        domain = elements(s, count, same)
        if domain and rng.random() < 0.1:
            domain.append(domain[0])
        args = []
        for d in domain:
            pick = s.pick()
            args += [d, s.ref(pick)]
        s.new_value(rng.choice(["fcn", "fcn", "fcnn"]), "fcn", *args)
    else:
        low = rng.choice([1, 1, 1, 0, 2, -1])
        s.new_value("fcni", "fcn", low, *elements(s, rng.randint(0, 4)))


def op_unary(s, name):
    i = s.pick()
    s.add(name, s.ref(i))


def op_pair(s, name, swap=False):
    rng = s.rng
    a = s.pick()
    if rng.random() < 0.6:
        b = s.pick(s.types[a])
    else:
        b = s.pick()
    s.add(name, s.ref(a), s.ref(b))


def path_for(s, target):
    rng = s.rng
    ty = s.types[target]
    path = []
    for _ in range(rng.randint(0, 2)):
        roll = rng.random()
        if roll < 0.5:
            wanted = {"tuple": "int", "fcn": rng.choice(["int", "str"]), "rec": "str"}.get(ty)
            pick = s.pick(wanted) if wanted else s.pick()
        else:
            pick = s.pick()
        if pick is None:
            break
        path.append(s.ref(pick))
    return path


def op_except(s):
    rng = s.rng
    target = s.pick("tuple", "rec", "fcn", "fcn", "set", "int") or s.pick()
    value = s.pick()
    if rng.random() < 0.7:
        path = path_for(s, target)
        s.new_value_op("except", s.ref(target), len(path), *path, s.ref(value))
    else:
        parts = []
        for _ in range(rng.randint(0, 2)):
            path = path_for(s, target)
            parts += [len(path), *path, s.ref(s.pick())]
        # cada exceção começa com o comprimento do seu caminho: é por ele que se contam
        n, at = 0, 0
        while at < len(parts):
            k = int(parts[at])
            at += 1 + k + 1
            n += 1
        s.new_value_op("excepts", s.ref(target), n, *parts)


def op_apply(s):
    rng = s.rng
    target = s.pick("tuple", "rec", "fcn", "fcn")
    if target is None:
        return op_unary(s, "print")
    ty = s.types[target]
    wanted = {"tuple": "int", "fcn": rng.choice(["int", "str", "mv", None]), "rec": "str"}.get(ty)
    arg = s.pick(wanted) if wanted else s.pick()
    if arg is None:
        arg = s.pick()
    kind = rng.choice(["apply", "apply", "applyargs", "select", "domain", "selectpath"])
    if kind == "domain":
        s.new_value_op("domain", s.ref(target))
    elif kind == "applyargs":
        s.new_value_op("applyargs", s.ref(target), *[s.ref(s.pick()) for _ in range(rng.randint(1, 2))])
    elif kind == "selectpath":
        s.new_value_op("selectpath", s.ref(target), *[s.ref(s.pick()) for _ in range(rng.randint(0, 2))])
    else:
        s.new_value_op(kind, s.ref(target), s.ref(arg))


def new_value_op(self, name, *args):
    self.add(name, *args)
    # o resultado é um valor novo (ou null): o tipo não importa para os sorteios seguintes
    self.types.append("any")


Script.new_value_op = new_value_op


def op_convert(s):
    kind = s.rng.choice(["tosetenum", "totuple", "torcd", "tofcn"])
    s.new_value_op(kind, s.ref(s.pick()))


def op_pprtext(s):
    rng = s.rng
    count = rng.randint(1, 30)
    parts = []
    for _ in range(count):
        roll = rng.random()
        if roll < 0.4:
            parts.append(str(rng.choice(INTS)))
        elif roll < 0.8:
            parts.append('"' + rng.choice(["abc", "a long string value", "x", "tab\\there"]) + '"')
        else:
            parts.append(rng.choice(["m1", "p_a", "TRUE", "FALSE", "1..5", "<<1, 2>>"]))
    shape = rng.choice(["set", "seq", "rec", "fcn", "subset", "plain"])
    if shape == "set":
        text = "{" + ", ".join(parts) + "}"
    elif shape == "seq":
        text = "<<" + ", ".join(parts) + ">>"
    elif shape == "rec":
        text = "[" + ", ".join(f"f{i} |-> {p}" for i, p in enumerate(parts)) + "]"
    elif shape == "fcn":
        text = "(" + " @@ ".join(f"{p} :> {q}" for p, q in zip(parts, reversed(parts))) + ")"
    elif shape == "subset":
        text = "SUBSET {" + ", ".join(parts) + "}"
    else:
        text = parts[0]
    if rng.random() < 0.15:
        text += rng.choice([" extra", "}", "  "])
    s.add("pprtext", esc(text), rng.choice([20, 40, 60, 80, 100]))


def random_text(rng, depth):
    """O texto de um valor aninhado, no formato do `toString` do TLC, para o formatador de colunas."""
    if depth <= 0 or rng.random() < 0.25:
        roll = rng.random()
        if roll < 0.35:
            return str(rng.choice(INTS + list(range(1000, 1100))))
        if roll < 0.7:
            return '"' + rng.choice(["abc", "a long string value to widen the line", "x", 'q\\"t', "é"]) + '"'
        return rng.choice(["m1", "p_a", "TRUE", "FALSE", "1..5", "10..200", "UNDEF"])
    kind = rng.choice(["set", "seq", "rec", "fcn", "subset", "set", "seq"])
    count = rng.randint(0, 9)
    inner = lambda: random_text(rng, depth - 1)
    if kind == "set":
        return "{" + ", ".join(inner() for _ in range(count)) + "}"
    if kind == "seq":
        return "<<" + ", ".join(inner() for _ in range(count)) + ">>"
    if kind == "rec":
        return "[" + ", ".join(f"{rng.choice(FIELDS)}{i} |-> {inner()}" for i in range(count)) + "]"
    if kind == "fcn":
        return "(" + " @@ ".join(f"{inner()} :> {inner()}" for _ in range(max(count, 1))) + ")"
    return "SUBSET " + inner()


def ppr_script(rng):
    """Um script só de `pprtext`: textos aninhados de vários tamanhos e larguras."""
    lines = []
    for _ in range(rng.randint(20, 60)):
        text = random_text(rng, rng.randint(1, 4))
        if rng.random() < 0.05:
            text += rng.choice([" extra", "}", ",", " |-> 1"])
        lines.append("pprtext\t" + esc(text) + "\t" + str(rng.choice([10, 20, 30, 40, 60, 80, 120])))
    return "\n".join(lines) + "\n"


KNOWN_TYPES = ("int", "str", "mv", "bool", "undef", "set", "interval", "tuple", "rec", "fcn")


def pick_for_fp(s):
    """Um valor para medir: em geral um dos construídos, às vezes o resultado de uma operação (que
    pode ser nulo)."""
    return s.pick(*KNOWN_TYPES) if s.rng.random() < 0.7 else s.pick()


def op_fp(s):
    """Uma operação de impressão digital: de um valor, do hash, de um estado ou de uma extensão."""
    rng = s.rng
    roll = rng.random()
    if roll < 0.5:
        s.add("fp", s.ref(pick_for_fp(s)))
    elif roll < 0.65:
        s.add("hash", s.ref(pick_for_fp(s)))
    elif roll < 0.85:
        s.add("fpstate", *[s.ref(pick_for_fp(s)) for _ in range(rng.randint(0, 4))])
    else:
        kind = rng.choice(["byte", "char", "int", "long", "str"])
        arg = {
            "byte": lambda: rng.randint(-300, 300),
            "char": lambda: rng.choice([rng.randint(0, 600), rng.randint(0, 65535)]),
            "int": lambda: rng.choice(INTS + [rng.randint(-2**31, 2**31 - 1)]),
            "long": lambda: rng.choice([0, -1, rng.randint(-2**63, 2**63 - 1)]),
            "str": lambda: esc(rng.choice(STRINGS + ["€", "😀", "x" * rng.randint(1, 30)])),
        }[kind]()
        seed = [f"{rng.getrandbits(64):x}"] if rng.random() < 0.3 else []
        s.add("fpx", kind, arg, *seed)


def generate_fp(rng):
    """Um script que mede a impressão digital de valores sorteados, com as operações que mudam o
    valor no lugar (normalização, EXCEPT, conversões) entre uma medição e outra."""
    s = Script(rng)
    build_pool(s)
    for _ in range(rng.randint(8, 40)):
        roll = rng.random()
        if roll < 0.45:
            op_fp(s)
        elif roll < 0.55:
            op_unary(s, rng.choice(["norm", "deepnorm", "isnorm", "print"]))
        elif roll < 0.65:
            op_pair(s, rng.choice(["cmp", "eq"]))
        elif roll < 0.75:
            op_except(s)
        elif roll < 0.82:
            op_convert(s)
        elif roll < 0.9:
            op_apply(s)
        else:
            make_composite(s)
    return "\n".join(s.lines) + "\n"


def generate(rng):
    s = Script(rng)
    build_pool(s)
    for _ in range(rng.randint(8, 40)):
        roll = rng.random()
        if roll < 0.14:
            op_unary(s, rng.choice(["print", "ppr", "size", "finite", "isnorm", "defined", "kind"]))
        elif roll < 0.22:
            op_unary(s, rng.choice(["norm", "deepnorm", "elems"]))
        elif roll < 0.42:
            op_pair(s, rng.choice(["cmp", "eq", "mem"]))
        elif roll < 0.58:
            op_except(s)
        elif roll < 0.74:
            op_apply(s)
        elif roll < 0.84:
            op_convert(s)
        elif roll < 0.92:
            op_pprtext(s)
        else:
            make_composite(s)
    return "\n".join(s.lines) + "\n"


def main():
    out, count = sys.argv[1], int(sys.argv[2])
    seed = int(sys.argv[3]) if len(sys.argv) > 3 else 1
    mode = sys.argv[4] if len(sys.argv) > 4 else "mixed"
    if mode not in ("mixed", "fp", "lazy", "perm"):
        raise SystemExit(f"modo desconhecido: {mode}")
    if mode == "lazy":
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        from gen_value_lazy import generate_lazy
    if mode == "perm":
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        from gen_value_perm import generate_perm
    os.makedirs(out, exist_ok=True)
    for index in range(count):
        if mode == "lazy":
            rng = random.Random(f"lazy-{seed}-{index}")
            text, prefix = generate_lazy(rng), "l"
        elif mode == "perm":
            rng = random.Random(f"perm-{seed}-{index}")
            text, prefix = generate_perm(rng), "p"
        elif mode == "fp":
            rng = random.Random(f"fp-{seed}-{index}")
            text, prefix = generate_fp(rng), "f"
        else:
            rng = random.Random(f"{seed}-{index}")
            # um em cada dez scripts é só de formatação de colunas
            text, prefix = (ppr_script(rng) if index % 10 == 9 else generate(rng)), "v"
        with open(os.path.join(out, f"{prefix}{seed}_{index:05d}.vscript"), "w", encoding="utf-8") as handle:
            handle.write(text)
    print(f"{count} scripts em {out}")


if __name__ == "__main__":
    main()
