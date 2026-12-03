"""Gera scripts de valores (`*.vscript`) com conjuntos preguiçosos sorteados: união, interseção,
diferença, união de conjuntos, partes de um conjunto, conjuntos de funções, de registros e de
tuplas, compostos uns dos outros e medidos por várias operações em sequência (a pertinência, a
normalização, a conversão e a impressão mudam o conjunto convertido em cache, e isso se vê).

Os tamanhos ficam pequenos: cada conjunto preguiçoso novo só entra se o número estimado de
elementos é pequeno. Nunca se gera um conjunto de registros ou de tuplas sem componentes (a
enumeração dele não acaba).
"""
from gen_value_scripts import FIELDS, INTS, MODELS, STRINGS, Script, esc

MAX_ESTIMATE = 120
LAZY_KINDS = ["cup", "cap", "diff", "unionv", "union", "subset", "sofcns", "sofrcds", "softuples"]
SET_LIKE = ("set", "interval", *LAZY_KINDS)


class Pool:
    """Os valores já definidos: o tipo, o número estimado de elementos e a referência."""

    def __init__(self, script):
        self.script = script
        self.rng = script.rng
        self.estimate = {}

    def add(self, kind, ty, estimate, *args):
        ref_index = self.script.new_value(kind, ty, *args)
        self.estimate[ref_index] = estimate
        return ref_index

    def set_likes(self):
        return [i for i, t in enumerate(self.script.types) if t in SET_LIKE]

    def pick_set_like(self, limit=MAX_ESTIMATE):
        candidates = [i for i in self.set_likes() if self.estimate.get(i, 1) <= limit]
        return self.rng.choice(candidates) if candidates else None

    def pick_any(self):
        return self.script.pick()

    def est(self, index):
        return self.estimate.get(index, 1)


def seed_pool(pool):
    s, rng = pool.script, pool.rng
    for value in rng.sample(INTS[:9], rng.randint(4, 6)):
        pool.add("int", "int", 1, value)
    for value in rng.sample(STRINGS[:12], rng.randint(2, 4)):
        pool.add("str", "str", 1, esc(value))
    if rng.random() < 0.5:
        pool.add("mv", "mv", 1, rng.choice(MODELS))
    if rng.random() < 0.08:
        pool.add("undef", "undef", 1)
    for _ in range(rng.randint(3, 5)):
        add_basic_set(pool)
    if rng.random() < 0.6:
        low = rng.choice([0, 1, 1, 2, -1])
        width = rng.randint(0, 3)
        pool.add("interval", "interval", width + 1, low, low + width)
    for _ in range(rng.randint(1, 3)):
        add_structured(pool)


def add_structured(pool):
    """Uma tupla, um registro ou uma função, para a pertinência e as comparações (não são conjuntos)."""
    rng = pool.rng
    kind = rng.choice(["tuple", "tuple", "rec", "fcn", "fcni"])
    ref = pool.script.ref
    if kind == "tuple":
        members = [pool.pick_any() for _ in range(rng.randint(0, 3))]
        pool.add("tuple", "tuple", 1, *[ref(m) for m in members if m is not None])
    elif kind == "rec":
        parts = []
        for name in rng.sample(FIELDS, rng.randint(0, 3)):
            parts += [esc(name), ref(pool.pick_any())]
        pool.add("rec", "rec", 1, *parts)
    elif kind == "fcn":
        domain = []
        for candidate in (pool.script.pick(rng.choice(["int", "str"])) for _ in range(rng.randint(0, 3))):
            if candidate is not None and candidate not in domain:
                domain.append(candidate)
        parts = []
        for d in domain:
            parts += [ref(d), ref(pool.pick_any())]
        pool.add("fcn", "fcn", 1, *parts)
    else:
        low = rng.choice([1, 1, 0, 2])
        pool.add("fcni", "fcn", 1, low, *[ref(pool.pick_any()) for _ in range(rng.randint(0, 3))])


def add_basic_set(pool):
    """Um conjunto enumerado, quase sempre de elementos do mesmo tipo (senão a normalização falha)."""
    rng = pool.rng
    ty = rng.choice(["int", "int", "int", "str", "str", "mv", "set", None])
    members = [pool.script.pick(ty) if ty else pool.pick_any() for _ in range(rng.randint(0, 4))]
    members = [m for m in members if m is not None]
    refs = [pool.script.ref(m) for m in members]
    pool.add(rng.choice(["set", "set", "setn"]), "set", len(refs), *refs)


def build_lazy(pool):
    """Um conjunto preguiçoso novo sobre os conjuntos do pool; não faz nada se não cabe."""
    s, rng = pool.script, pool.rng
    kind = rng.choice(LAZY_KINDS)
    mostly = lambda: pool.pick_set_like() if rng.random() < 0.9 else pool.pick_any()  # noqa: E731
    if kind in ("cup", "cap", "diff"):
        a, b = mostly(), mostly()
        if a is None or b is None:
            return
        estimate = {"cup": pool.est(a) + pool.est(b), "cap": min(pool.est(a), pool.est(b)), "diff": pool.est(a)}[kind]
        pool.add(kind, kind, estimate, s.ref(a), s.ref(b))
    elif kind in ("unionv", "union"):
        inner = [pool.pick_set_like(30) for _ in range(rng.randint(0, 3))]
        inner = [i for i in inner if i is not None]
        outer = pool.add("set", "set", len(inner), *[s.ref(i) for i in inner])
        pool.add(kind, kind, sum(pool.est(i) for i in inner) or 1, s.ref(outer))
    elif kind == "subset":
        a = pool.pick_set_like(6)
        if a is None:
            return
        pool.add("subset", "subset", 2 ** pool.est(a), s.ref(a))
    elif kind == "sofcns":
        d, r = pool.pick_set_like(6), mostly()
        if d is None or r is None:
            return
        estimate = pool.est(r) ** pool.est(d)
        if estimate > MAX_ESTIMATE:
            return
        pool.add("sofcns", "sofcns", estimate, s.ref(d), s.ref(r))
    elif kind == "sofrcds":
        count = rng.randint(1, 3)
        names = rng.sample(FIELDS, count)
        if rng.random() < 0.05:
            names.append(names[0])
        parts, estimate = [], 1
        for name in names:
            child = mostly()
            if child is None:
                return
            estimate *= pool.est(child)
            parts += [esc(name), s.ref(child)]
        if estimate > MAX_ESTIMATE:
            return
        pool.add(rng.choice(["sofrcds", "sofrcds", "sofrcdsn"]), "sofrcds", estimate, *parts)
    else:
        count = rng.randint(1, 3)
        children, estimate = [], 1
        for _ in range(count):
            child = mostly()
            if child is None:
                return
            estimate *= pool.est(child)
            children.append(s.ref(child))
        if estimate > MAX_ESTIMATE:
            return
        pool.add("softuples", "softuples", estimate, *children)


def operate(pool):
    """Uma operação sobre um valor do pool, de preferência um conjunto."""
    s, rng = pool.script, pool.rng
    a = pool.pick_set_like(10**9) if rng.random() < 0.85 else pool.pick_any()
    if a is None:
        return
    roll = rng.random()
    if roll < 0.40:
        s.add(rng.choice(["print", "size", "finite", "isnorm", "defined", "kind", "empty", "fp", "hash",
                          "elems", "elemsn", "ppr"]), s.ref(a))
    elif roll < 0.50:
        s.add(rng.choice(["norm", "deepnorm"]), s.ref(a))
    elif roll < 0.60:
        member = s.pick(rng.choice(["int", "int", "str", "set", "tuple", "rec", "fcn", "mv"])) or pool.pick_any()
        s.add("mem", s.ref(member), s.ref(a))
    elif roll < 0.68:
        b = pool.pick_set_like(10**9) if rng.random() < 0.9 else pool.pick_any()
        if b is not None:
            s.add("subseteq", s.ref(a), s.ref(b))
    elif roll < 0.80:
        b = pool.pick_set_like(10**9) if rng.random() < 0.85 else pool.pick_any()
        if b is not None:
            s.add(rng.choice(["cmp", "eq"]), s.ref(a), s.ref(b))
    elif roll < 0.86:
        b = pool.pick_set_like(10**9) if rng.random() < 0.85 else pool.pick_any()
        if b is not None:
            s.new_value_op(rng.choice(["rcup", "rcap", "rdiff"]), s.ref(a), s.ref(b))
    elif roll < 0.92:
        s.new_value_op("tosetenum", s.ref(a))
        pool.estimate[len(s.types) - 1] = pool.est(a)
        s.types[-1] = "set"
    else:
        path = [s.ref(pool.pick_any())] if rng.random() < 0.5 else []
        s.new_value_op("except", s.ref(a), len(path), *path, s.ref(pool.pick_any()))


def generate_lazy(rng):
    s = Script(rng)
    pool = Pool(s)
    seed_pool(pool)
    for _ in range(rng.randint(10, 45)):
        roll = rng.random()
        if roll < 0.30:
            build_lazy(pool)
        elif roll < 0.38:
            add_basic_set(pool)
        else:
            operate(pool)
    return "\n".join(s.lines) + "\n"
