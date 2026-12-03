"""Gera scripts de valores (`*.vscript`) que permutam valores de modelo: valores compostos cheios de
valores de modelo (tipados e sem tipo), permutações sorteadas aplicadas a eles e, sobre cada
resultado, as operações que a simetria usa (comparar, imprimir, normalizar, imprimir a digital).
"""
from gen_value_scripts import FIELDS, INTS, STRINGS, Script, esc

MODEL_NAMES = ["m1", "m2", "m3", "m4", "p_a", "p_b", "p_c", "q_x", "q_y", "ab"]


def build(s):
    rng = s.rng
    models = []
    for name in rng.sample(MODEL_NAMES, rng.randint(2, 5)):
        models.append(s.new_value("mv", "mv", name))
    for _ in range(rng.randint(1, 3)):
        s.new_value("int", "int", rng.choice(INTS))
    for _ in range(rng.randint(0, 2)):
        s.new_value("str", "str", esc(rng.choice(STRINGS)))
    return models


def pick_mix(s, models, mv_bias=0.7):
    rng = s.rng
    if rng.random() < mv_bias:
        return s.ref(rng.choice(models))
    return s.ref(s.pick())


def composite(s, models):
    rng = s.rng
    kind = rng.choice(["set", "set", "tuple", "rec", "fcn", "fcn", "fcni"])
    if kind == "set":
        same_models = rng.random() < 0.7
        elems = [s.ref(rng.choice(models)) if same_models else pick_mix(s, models) for _ in range(rng.randint(0, 5))]
        s.new_value(rng.choice(["set", "set", "setn"]), "set", *elems)
    elif kind == "tuple":
        s.new_value("tuple", "tuple", *[pick_mix(s, models) for _ in range(rng.randint(0, 4))])
    elif kind == "rec":
        args = []
        for name in rng.sample(FIELDS, rng.randint(0, 4)):
            args += [esc(name), pick_mix(s, models)]
        s.new_value(rng.choice(["rec", "rec", "recn"]), "rec", *args)
    elif kind == "fcn":
        domain = []
        for _ in range(rng.randint(0, 4)):
            ref = pick_mix(s, models, 0.85)
            if ref not in domain:
                domain.append(ref)
        args = []
        for d in domain:
            args += [d, pick_mix(s, models)]
        s.new_value(rng.choice(["fcn", "fcn", "fcnn"]), "fcn", *args)
    else:
        low = rng.choice([1, 1, 0, 2])
        s.new_value("fcni", "fcn", low, *[pick_mix(s, models) for _ in range(rng.randint(0, 4))])


def permutation(s, models):
    """Uma permutação sorteada dos valores de modelo, como pares origem e imagem."""
    rng = s.rng
    images = models[:]
    rng.shuffle(images)
    pairs = []
    for source, image in zip(models, images):
        if rng.random() < 0.85:
            pairs += [s.ref(source), s.ref(image)]
    return pairs


def generate_perm(rng):
    s = Script(rng)
    models = build(s)
    for _ in range(rng.randint(3, 8)):
        composite(s, models)
    results = []
    for _ in range(rng.randint(6, 30)):
        roll = rng.random()
        if roll < 0.3:
            target = s.pick("set", "tuple", "rec", "fcn", "mv")
            pairs = permutation(s, models)
            s.new_value_op("permute", s.ref(target), len(pairs) // 2, *pairs)
            results.append((target, len(s.types) - 1))
        elif roll < 0.5 and results:
            original, result = rng.choice(results)
            s.add(rng.choice(["cmp", "eq"]), s.ref(original), s.ref(result))
        elif roll < 0.62 and results:
            (_, first), (_, second) = rng.choice(results), rng.choice(results)
            s.add(rng.choice(["cmp", "eq"]), s.ref(first), s.ref(second))
        elif roll < 0.72 and results:
            s.add(rng.choice(["print", "isnorm", "norm", "deepnorm", "fp", "hash"]), s.ref(rng.choice(results)[1]))
        elif roll < 0.78:
            s.add(rng.choice(["norm", "deepnorm", "print"]), s.ref(s.pick()))
        elif roll < 0.84 and len(results) > 1:
            # a permutação composta: aplicar duas em sequência ao mesmo valor
            original, result = rng.choice(results)
            pairs = permutation(s, models)
            s.new_value_op("permute", s.ref(result), len(pairs) // 2, *pairs)
            results.append((original, len(s.types) - 1))
        else:
            composite(s, models)
    return "\n".join(s.lines) + "\n"
