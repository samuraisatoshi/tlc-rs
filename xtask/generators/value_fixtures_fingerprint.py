"""As fixtures dirigidas da impressão digital de 64 bits (régua de valores): as extensões de `FP64`
sozinhas, cada tipo de valor, a normalização que a impressão faz no lugar, o estado e os erros."""
from value_fixtures_core import fixture

SEEDS = [None, "0", "ffffffffffffffff", "123456789abcdef0"]


@fixture("fp_primitives")
def _(s):
    cases = {
        "byte": [0, 1, 127, 128, 255, -1, -128, 256, -129],
        "char": [0, 65, 255, 256, 321, 65535],
        "int": [0, 1, -1, 305419896, 2147483647, -2147483648],
        "long": [0, 1, -1, 4294967296, 9223372036854775807, -9223372036854775808],
        "str": ["", "a", "abc", "é", "€", "¬", "😀", "a\\tb", "x" * 40],
    }
    for kind, args in cases.items():
        for arg in args:
            s.op("fpx", kind, arg)
    for seed in SEEDS[1:]:
        for kind, arg in [("byte", 7), ("char", 321), ("int", -5), ("long", 1 << 40), ("str", "seed")]:
            s.op("fpx", kind, arg, seed)


@fixture("fp_atoms")
def _(s):
    atoms = [s.bool(True), s.bool(False)]
    atoms += [s.int(n) for n in (0, 1, -1, 255, 256, 65536, 2147483647, -2147483648)]
    # o caractere entra pelo byte baixo: "€" (U+20AC) e "¬" (U+00AC) têm a mesma impressão
    atoms += [s.str(t) for t in ("", "a", "abc", "A", "é", "€", "¬", "a b", 'q"t', "tab\\there", "😀")]
    for atom in atoms:
        s.op("fp", atom)
        s.op("hash", atom)
    s.op("fp", s.undef())
    s.op("hash", s.undef())


@fixture("fp_model_values_use_the_interning_number")
def _(s):
    # o texto do nome não entra na impressão do valor de modelo: entra o número de internação
    first = s.str("z")
    a, z, b = s.mv("a"), s.mv("z"), s.mv("b")
    for value in (first, a, z, b):
        s.op("fp", value)
    s.op("fpstate", a, b)
    s.op("fpstate", b, a)
    other = s.str("a")
    s.op("fp", other)
    st = s.set(b, a, z)
    s.op("fp", st)
    s.op("print", st)


@fixture("fp_sets_normalize_in_place")
def _(s):
    one, two, three = s.int(1), s.int(2), s.int(3)
    messy = s.set(three, one, two, one)
    s.op("isnorm", messy)
    s.op("fp", messy)
    s.op("isnorm", messy)
    s.op("size", messy)
    ordered = s.set(one, two, three, normalized=True)
    s.op("fp", ordered)
    empty = s.set()
    s.op("fp", empty)
    nested = s.set(s.set(two, one), s.set(), s.set(three))
    s.op("fp", nested)
    s.op("print", nested)
    tuples = s.set(s.tuple(two), s.tuple(one, one), s.tuple())
    s.op("fp", tuples)
    strings = s.set(s.str("q"), s.str("b"), s.str("a"))
    s.op("fp", strings)
    s.op("print", strings)


@fixture("fp_interval_is_the_same_as_the_set_of_its_elements")
def _(s):
    for low, high in [(1, 3), (3, 1), (0, 0), (-2, 2), (5, 5), (1, 200), (-3, -1)]:
        interval = s.interval(low, high)
        s.op("fp", interval)
        s.op("hash", interval)
        ints = [s.int(n) for n in range(low, min(high, low + 5) + 1)] if low <= high else []
        if high - low < 5:
            s.op("fp", s.set(*ints, normalized=True))


@fixture("fp_tuples_records_and_functions")
def _(s):
    one, two, three = s.int(1), s.int(2), s.int(3)
    a, b = s.str("a"), s.str("b")
    tup = s.tuple(a, one)
    s.op("fp", tup)
    s.op("fp", s.tuple())
    s.op("fp", s.tuple(tup, s.tuple()))
    # a tupla e a função de 1..n têm a mesma impressão
    s.op("fp", s.fcni(1, a, one))
    s.op("fp", s.fcn(one, a, two, one, normalized=True))
    s.op("fp", s.fcni(0, a, one))
    s.op("fp", s.fcni(-1, a, one, two))
    s.op("fp", s.fcni(5))
    # o domínio fora de ordem é ordenado pela impressão
    unordered = s.fcn(three, a, one, b, two, one)
    s.op("isnorm", unordered)
    s.op("fp", unordered)
    s.op("isnorm", unordered)
    s.op("print", unordered)
    # o registro e a função de cadeias têm a mesma impressão
    rec = s.rec("a", one, "b", two)
    s.op("fp", rec)
    s.op("fp", s.fcn(a, one, b, two))
    s.op("fp", s.rec())
    s.op("fp", s.fcn())
    # os campos pela ordem de internação, não pela alfabética: "z" foi internado antes de "k"
    late = s.rec("z", one, "k", two, "m", three)
    s.op("fp", late)
    s.op("print", late)
    s.op("fp", s.rec("k", late, "z", s.set(late)))


@fixture("fp_state_folds_the_values_in_order")
def _(s):
    one, two = s.int(1), s.int(2)
    a, b = s.str("a"), s.str("b")
    st = s.set(two, one)
    s.op("fpstate")
    s.op("fpstate", one)
    s.op("fpstate", one, two)
    s.op("fpstate", two, one)
    s.op("fpstate", a, st, b)
    s.op("isnorm", st)
    s.op("fpstate", s.tuple(one, a), s.rec("x", st), s.interval(1, 3), s.mv("m"))
    s.op("fpstate", one, one, one)


@fixture("fp_errors")
def _(s):
    one, two, a, m = s.int(1), s.int(2), s.str("a"), s.mv("m")
    undef = s.undef()
    # um valor indefinido, sozinho ou dentro de qualquer composto
    s.op("fp", s.set(undef))
    s.op("fp", s.tuple(one, undef))
    s.op("fp", s.rec("a", undef))
    s.op("fp", s.fcn(one, undef))
    s.op("fp", s.fcn(undef, one))
    s.op("fpstate", one, undef)
    # a normalização que a impressão faz falha com elementos que não se comparam
    mixed = s.set(one, a)
    s.op("fp", mixed)
    s.op("isnorm", mixed)
    s.op("fp", s.set(m, one))
    s.op("fp", s.set(a, a))
    s.op("fp", s.fcn(one, a, one, two))
    s.op("fp", s.rec("a", one, "a", two))
    s.op("fp", s.fcn(one, a, a, one))
    # o tamanho do intervalo estoura
    s.op("fp", s.interval(-2147483648, 2147483647))
    s.op("hash", s.interval(-1, 2147483647))
    # um valor nulo no meio
    gone = s.result("except", one, 1, one, a)
    s.op("fp", gone)
    s.op("fp", s.tuple(one, gone))
    s.op("fpstate", one, gone)
    s.op("hash", gone)
