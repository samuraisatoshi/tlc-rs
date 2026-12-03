"""As fixtures dirigidas dos conjuntos preguiçosos (régua de valores): união, interseção, diferença,
união de conjuntos, partes de um conjunto, conjuntos de funções, de registros e de tuplas, com a
ordem da enumeração, o conjunto convertido em cache, a normalização, a igualdade e os erros."""
from value_fixtures_core import fixture

EVERY = ("print", "size", "finite", "isnorm", "defined", "kind", "empty", "fp", "hash")


def inspect(s, value, *ops):
    for op in ops or EVERY:
        s.op(op, value)


def ints(s, *numbers):
    return [s.int(n) for n in numbers]


@fixture("lazy_cup_cap_diff_basics")
def _(s):
    one, two, three, five = ints(s, 1, 2, 3, 5)
    left = s.set(three, one, two)
    right = s.set(two, five)
    for make in ("cup", "cap", "diff"):
        value = s.define(make, left, right)
        inspect(s, value)
        s.op("elems", value)
        s.op("elemsn", value)
        s.op("mem", five, value)
        s.op("mem", three, value)
        s.result("tosetenum", value)
    for make, left, right in [("cup", s.interval(1, 3), s.interval(7, 9)),
                              ("cap", s.interval(1, 5), s.interval(4, 9)),
                              ("diff", s.interval(1, 5), s.set(s.int(2), s.int(4)))]:
        value = s.define(make, left, right)
        inspect(s, value, "print", "elems", "size")


@fixture("lazy_cache_state_is_observable")
def _(s):
    one, two, three = ints(s, 1, 2, 3)
    a = s.define("cup", s.set(three, one), s.set(two))
    s.op("isnorm", a)
    s.op("mem", two, a)
    s.op("isnorm", a)
    s.op("size", a)
    s.op("isnorm", a)
    s.op("print", a)
    # a normalização sem conversão normaliza os componentes
    b = s.define("cup", s.set(three, one), s.set(two, one))
    s.op("norm", b)
    s.op("isnorm", b)
    s.op("fp", b)
    s.op("isnorm", b)
    # deepNormalize antes de converter marca o conjunto, e a conversão normaliza fundo
    c = s.define("cap", s.set(three, two, one), s.set(two, three))
    s.op("deepnorm", c)
    s.op("isnorm", c)
    s.op("size", c)
    s.op("isnorm", c)
    s.op("print", c)
    d = s.define("diff", s.set(three, one, two), s.set(one))
    s.op("isnorm", d)
    s.op("elems", d)
    s.op("isnorm", d)
    e = s.result("tosetenum", d)
    s.op("isnorm", e)
    s.op("print", e)
    f = s.define("diff", s.set(one, two, three, normalized=True), s.set(two))
    s.op("isnorm", f)
    g = s.result("tosetenum", f)
    s.op("isnorm", g)


@fixture("lazy_flags_of_the_converted_set")
def _(s):
    one, two, three = ints(s, 1, 2, 3)
    unsorted = s.set(three, one, two)
    sorted_set = s.set(one, two, three, normalized=True)
    # a marca do conjunto convertido é lida depois de enumerar (e enumerar normaliza)
    for make, first, second in [
        ("cap", unsorted, s.set(two, one)),
        ("cap", sorted_set, s.set(two, one)),
        ("diff", unsorted, s.set(one)),
        ("diff", sorted_set, s.set(one)),
        ("cup", sorted_set, sorted_set),
    ]:
        value = s.define(make, first, second)
        converted = s.result("tosetenum", value)
        s.op("isnorm", converted)
        s.op("isnorm", first)
        s.op("print", converted)


@fixture("lazy_subset_order")
def _(s):
    one, two, three, four = ints(s, 1, 2, 3, 4)
    for source in [s.set(), s.set(one), s.set(three, one, two), s.set(four, one, three, two),
                   s.interval(1, 3), s.interval(3, 1), s.set(s.str("b"), s.str("a"))]:
        value = s.define("subset", source)
        s.op("elems", value)
        s.op("elemsn", value)
        s.op("size", value)
        s.op("isnorm", value)
        s.op("print", value)
        s.op("fp", value)
        s.op("empty", value)
    nested = s.define("subset", s.define("subset", s.set(one, two)))
    s.op("elems", nested)
    s.op("size", nested)
    s.op("print", nested)


@fixture("lazy_subset_membership_and_inclusion")
def _(s):
    one, two, three = ints(s, 1, 2, 3)
    big = s.define("subset", s.set(one, two, three))
    s.op("mem", s.set(one, two), big)
    s.op("mem", s.set(), big)
    s.op("mem", s.set(one, s.int(9)), big)
    s.op("mem", s.interval(1, 2), big)
    s.op("mem", one, big)
    s.op("mem", s.tuple(one), big)
    small = s.define("subset", s.set(one, two))
    s.op("subseteq", small, big)
    s.op("subseteq", big, small)
    s.op("subseteq", s.interval(2, 3), s.interval(1, 5))
    s.op("subseteq", s.interval(2, 9), s.interval(1, 5))
    s.op("subseteq", s.set(one), big)
    s.op("subseteq", s.set(s.set(one)), big)
    s.op("eq", small, s.define("subset", s.set(two, one)))
    s.op("cmp", small, big)
    s.op("eq", small, big)
    s.op("eq", small, s.set(s.set(), s.set(one), s.set(two), s.set(one, two)))


@fixture("lazy_subset_size_limits")
def _(s):
    for high in (30, 31, 40):
        value = s.define("subset", s.interval(1, high))
        s.op("size", value)
        s.op("print", value)
    s.op("finite", s.define("subset", s.interval(1, 3)))
    for bad in (s.int(5), s.tuple(s.int(1), s.int(2)), s.str("x")):
        value = s.define("subset", bad)
        s.op("size", value)
        s.op("elems", value)
        s.op("print", value)
        s.op("finite", value)


@fixture("lazy_subset_of_seven_prints_lazily")
def _(s):
    for high in (6, 7, 8):
        value = s.define("subset", s.interval(1, high))
        s.op("print", value)
        s.op("size", value)
    s.op("print", s.define("subset", s.define("subset", s.interval(1, 2))))


@fixture("lazy_set_of_functions")
def _(s):
    one, two = ints(s, 1, 2)
    a, b = s.str("a"), s.str("b")
    domain = s.set(two, one)
    value = s.define("sofcns", domain, s.set(b, a))
    inspect(s, value)
    s.op("elems", value)
    s.op("elemsn", value)
    s.op("isnorm", domain)
    s.result("tosetenum", value)
    s.op("mem", s.fcn(one, a, two, b), value)
    s.op("mem", s.tuple(a, b), value)
    s.op("mem", s.tuple(a), value)
    s.op("mem", s.tuple(one, b), value)
    s.op("mem", s.fcni(1, b, b), value)
    s.op("mem", s.rec("a", one), value)
    s.op("mem", one, value)
    s.op("mem", s.mv("m"), value)
    # domínio ou contradomínio vazio
    s.op("elems", s.define("sofcns", s.set(), s.set(a)))
    s.op("size", s.define("sofcns", s.set(), s.set(a)))
    s.op("elems", s.define("sofcns", domain, s.set()))
    s.op("size", s.define("sofcns", domain, s.set()))
    s.op("elems", s.define("sofcns", s.interval(1, 2), s.interval(0, 1)))


@fixture("lazy_set_of_functions_errors_and_limits")
def _(s):
    a, b = s.str("a"), s.str("b")
    for domain, range_ in [(s.tuple(a, b), s.set(a)), (s.set(a), s.tuple(a, b)), (s.int(3), s.set(a)),
                           (s.interval(1, 40), s.set(a, b)), (s.interval(1, 11), s.set(a, b)),
                           (s.interval(1, 3), s.interval(1, 20))]:
        value = s.define("sofcns", domain, range_)
        s.op("size", value)
        s.op("print", value)
        s.op("finite", value)
        s.op("elems", value)
        s.op("isnorm", value)
    big = s.define("sofcns", s.interval(1, 3), s.interval(1, 20))
    s.op("mem", s.fcni(1, s.int(1), s.int(2), s.int(30)), big)
    s.op("mem", s.fcni(1, s.int(1), s.int(2), s.int(3)), big)


@fixture("lazy_set_of_functions_equality")
def _(s):
    one, two, a, b = s.int(1), s.int(2), s.str("a"), s.str("b")
    f1 = s.define("sofcns", s.set(one, two), s.set(a, b))
    f2 = s.define("sofcns", s.set(two, one), s.set(b, a))
    f3 = s.define("sofcns", s.set(one), s.set(a, b))
    s.op("eq", f1, f2)
    s.op("eq", f1, f3)
    s.op("cmp", f1, f2)
    s.op("cmp", f1, f3)
    s.op("eq", f1, s.result("tosetenum", f2))
    s.op("eq", f1, one)
    s.op("cmp", f1, one)
    s.op("isnorm", f1)
    s.op("isnorm", f2)


@fixture("lazy_set_of_records")
def _(s):
    one, two, three = ints(s, 1, 2, 3)
    a, b = s.str("a"), s.str("b")
    # os nomes entram na ordem em que são internados, não na alfabética
    value = s.define("sofrcds", "z", s.set(one, two), "k", s.set(a, b))
    inspect(s, value)
    s.op("elems", value)
    s.op("elemsn", value)
    s.result("tosetenum", value)
    sorted_value = s.define("sofrcdsn", "z", s.set(one), "k", s.set(a))
    s.op("elems", sorted_value)
    s.op("mem", s.rec("z", one, "k", a), value)
    s.op("mem", s.rec("k", a, "z", one), value)
    s.op("mem", s.rec("z", three, "k", a), value)
    s.op("mem", s.rec("z", one), value)
    s.op("mem", s.fcn(s.str("z"), one, s.str("k"), a), value)
    s.op("mem", s.tuple(), value)
    s.op("mem", one, value)
    s.op("mem", s.mv("m"), value)
    # nomes repetidos, conjuntos que não se enumeram e estouro do tamanho
    dup = s.define("sofrcds", "x", s.set(one), "x", s.set(two))
    s.op("print", dup)
    for pairs in [("p", s.tuple(one, two)), ("p", s.set(one), "q", s.int(3))]:
        value = s.define("sofrcds", *pairs)
        s.op("elems", value)
        s.op("size", value)
        s.op("print", value)
    big = s.define("sofrcds", "u", s.interval(1, 50000), "v", s.interval(1, 50000))
    s.op("size", big)
    s.op("print", big)
    s.op("finite", big)


@fixture("lazy_set_of_records_equality")
def _(s):
    one, two, a, b = s.int(1), s.int(2), s.str("a"), s.str("b")
    r1 = s.define("sofrcds", "p", s.set(one, two), "q", s.set(a))
    r2 = s.define("sofrcds", "q", s.set(a), "p", s.set(two, one))
    r3 = s.define("sofrcds", "p", s.set(one), "q", s.set(a))
    s.op("eq", r1, r2)
    s.op("eq", r1, r3)
    s.op("cmp", r1, r2)
    s.op("cmp", r1, r3)
    empty = s.define("sofrcds", "p", s.set(), "q", s.set(a))
    s.op("eq", r1, empty)
    s.op("eq", empty, s.define("sofrcds", "w", s.set()))
    s.op("empty", empty)
    s.op("isnorm", r1)


@fixture("lazy_set_of_tuples")
def _(s):
    one, two, three = ints(s, 1, 2, 3)
    a, b = s.str("a"), s.str("b")
    value = s.define("softuples", s.set(two, one), s.set(b, a))
    inspect(s, value)
    s.op("elems", value)
    s.op("elemsn", value)
    s.result("tosetenum", value)
    s.op("mem", s.tuple(one, a), value)
    s.op("mem", s.tuple(a, one), value)
    s.op("mem", s.tuple(one), value)
    s.op("mem", s.tuple(one, a, a), value)
    s.op("mem", s.fcni(1, one, a), value)
    s.op("mem", s.fcn(one, one, three, a), value)
    s.op("mem", s.fcn(a, one), value)
    s.op("mem", s.rec("a", one), value)
    s.op("mem", s.rec(), value)
    s.op("mem", one, value)
    s.op("mem", s.mv("m"), value)
    s.op("elems", s.define("softuples", s.set(), s.set(a)))
    s.op("elems", s.define("softuples", s.set(a)))
    s.op("elems", s.define("softuples", s.interval(1, 3), s.interval(1, 2), s.set(a)))
    for pair in [(s.tuple(a), s.set(a)), (s.set(a), s.int(1))]:
        value = s.define("softuples", *pair)
        s.op("elems", value)
        s.op("print", value)
        s.op("size", value)
    big = s.define("softuples", s.interval(1, 50000), s.interval(1, 50000))
    s.op("size", big)
    s.op("print", big)
    s.op("finite", big)


@fixture("lazy_set_of_tuples_equality")
def _(s):
    one, two, a = s.int(1), s.int(2), s.str("a")
    t1 = s.define("softuples", s.set(one, two), s.set(a))
    t2 = s.define("softuples", s.set(two, one), s.set(a))
    t3 = s.define("softuples", s.set(one), s.set(a))
    s.op("eq", t1, t2)
    s.op("eq", t1, t3)
    s.op("cmp", t1, t2)
    s.op("cmp", t1, t3)
    s.op("eq", s.define("softuples", s.set(), s.set(a)), s.define("softuples", s.set(one), s.set()))
    s.op("eq", t1, s.result("tosetenum", t2))
    s.op("eq", t1, s.define("softuples", s.set(one, two)))


@fixture("lazy_union")
def _(s):
    one, two, three = ints(s, 1, 2, 3)
    inner = s.set(s.set(two, one), s.set(three, two), s.set())
    # a união de conjuntos enumerados de conjuntos enumerados já sai calculada
    folded = s.define("union", inner)
    s.op("print", folded)
    s.op("kind", folded)
    s.op("isnorm", folded)
    lazy = s.define("unionv", inner)
    inspect(s, lazy)
    s.op("elems", lazy)
    s.op("elemsn", lazy)
    s.op("mem", three, lazy)
    s.op("mem", s.int(9), lazy)
    s.result("tosetenum", lazy)
    over = s.define("union", s.set(s.interval(1, 2), s.set(three)))
    inspect(s, over)
    s.op("elems", over)
    s.op("print", s.define("union", s.set()))
    s.op("elems", s.define("unionv", s.set()))
    s.op("elems", s.define("unionv", s.set(s.set(), s.set())))
    s.op("elems", s.define("union", s.define("subset", s.set(one, two))))
    s.op("elems", s.define("union", s.define("cup", s.set(s.set(one)), s.set(s.set(two)))))


@fixture("lazy_union_errors")
def _(s):
    one, two = ints(s, 1, 2)
    bad = s.define("unionv", s.set(s.set(one), one))
    s.op("elems", bad)
    s.op("size", bad)
    s.op("print", bad)
    s.op("finite", bad)
    s.op("mem", two, bad)
    mixed = s.define("union", s.set(s.set(one), s.set(s.str("a"))))
    s.op("print", mixed)
    s.op("elems", s.define("unionv", s.set(s.set(one), s.str("a"))))
    # elementos que se repetem sob `equals` e não se comparam
    s.define("union", s.set(s.set(one, s.str("a")), s.set(one)))


@fixture("lazy_non_enumerable_operands")
def _(s):
    one, two = ints(s, 1, 2)
    tup = s.tuple(one, two)
    st = s.set(one)
    for make, left, right in [("cup", tup, st), ("cup", st, tup), ("cap", tup, st), ("cap", st, tup),
                              ("cap", tup, tup), ("diff", tup, st), ("diff", st, tup), ("cup", tup, tup)]:
        value = s.define(make, left, right)
        s.op("elems", value)
        s.op("size", value)
        s.op("print", value)
        s.op("finite", value)
        s.op("mem", one, value)
        s.op("isnorm", value)


@fixture("lazy_except_and_errors")
def _(s):
    one, two = ints(s, 1, 2)
    st = s.set(one)
    values = [
        s.define("cup", st, st), s.define("cap", st, st), s.define("diff", st, st),
        s.define("unionv", s.set(st)), s.define("subset", st), s.define("sofcns", st, st),
        s.define("sofrcds", "a", st), s.define("softuples", st, st),
    ]
    for value in values:
        s.result("except", value, 0, two)
        s.result("except", value, 1, one, two)
        s.result("excepts", value, 0)
        s.result("excepts", value, 1, 1, one, two)
        s.op("cmp", value, one)
        s.op("eq", value, one)
        s.op("cmp", value, s.mv("m"))
        s.op("eq", value, s.mv("p_typed"))


@fixture("lazy_sets_nested")
def _(s):
    one, two, a, b = s.int(1), s.int(2), s.str("a"), s.str("b")
    d, r = s.set(one, two), s.set(a, b)
    functions = s.define("sofcns", d, r)
    powerset = s.define("subset", functions)
    s.op("size", powerset)
    s.op("print", powerset)
    s.op("elemsn", powerset)
    fcn = s.fcn(one, a, two, b)
    s.op("mem", s.set(fcn), powerset)
    s.op("mem", s.set(fcn, s.fcn(one, a, two, a)), powerset)
    s.op("mem", s.set(s.fcn(one, s.int(3))), powerset)
    over_subsets = s.define("sofcns", d, s.define("subset", r))
    s.op("size", over_subsets)
    s.op("elems", over_subsets)
    s.op("print", over_subsets)
    flat = s.define("unionv", s.define("subset", d))
    s.op("elems", flat)
    s.op("size", flat)
    cross = s.define("softuples", s.define("subset", d), s.define("sofrcds", "p", d))
    s.op("size", cross)
    s.op("elems", cross)
    s.op("mem", s.tuple(s.set(one), s.rec("p", two)), cross)
    s.op("mem", s.tuple(s.set(one), s.rec("p", s.int(5))), cross)
    mixed = s.define("cup", s.define("subset", d), s.define("subset", s.set(one, s.int(3))))
    s.op("elems", mixed)
    s.op("size", mixed)
    s.op("print", mixed)
    s.op("fp", mixed)


@fixture("lazy_defined_and_deep_normalize")
def _(s):
    one, two = ints(s, 1, 2)
    undef = s.undef()
    st = s.set(two, one)
    for make, args in [("cup", (st, s.set(undef))), ("cap", (s.set(undef), st)), ("diff", (st, s.set(undef))),
                       ("unionv", (s.set(s.set(undef)),)), ("subset", (s.set(undef),)),
                       ("sofcns", (s.set(undef), st)), ("sofrcds", ("a", s.set(undef))),
                       ("softuples", (st, s.set(undef)))]:
        value = s.define(make, *args)
        s.op("defined", value)
        s.op("deepnorm", value)
        s.op("isnorm", value)
        s.op("print", value)
        s.op("fp", value)
    clean = s.define("cup", st, st)
    s.op("deepnorm", clean)
    s.op("isnorm", clean)
    s.op("isnorm", st)
    s.op("elems", clean)


@fixture("lazy_set_that_contains_itself_is_normalized_during_the_search")
def _(s):
    # procurar um conjunto em si mesmo compara os elementos com ele, e isso o normaliza no meio da busca
    one, two = ints(s, 1, 2)
    inner = s.set(two, one, two)
    outer = s.set(inner, s.set(one, two))
    s.op("isnorm", outer)
    s.op("mem", outer, outer)
    s.op("isnorm", outer)
    s.op("print", outer)
    again = s.set(s.set(one), s.set(two), s.set(one))
    s.op("mem", again, again)
    s.op("print", again)
    lazy = s.define("cup", again, again)
    s.op("mem", lazy, lazy)
    s.op("mem", again, lazy)
    s.op("print", lazy)


@fixture("reducible_union_intersection_and_difference")
def _(s):
    one, two, three, four, a = s.int(1), s.int(2), s.int(3), s.int(4), s.str("a")
    unsorted = s.set(three, one, two, one)
    normalized = s.set(one, two, three, normalized=True)
    interval = s.interval(2, 5)
    empty_interval = s.interval(3, 1)
    others = [s.set(two, four), s.interval(3, 6), s.set(), s.set(one, a), s.define("subset", s.set(one)),
              s.tuple(one), s.define("cup", s.set(one), s.set(four))]
    for this in (unsorted, normalized, interval, empty_interval, s.set()):
        for other in others:
            for op in ("rcup", "rcap", "rdiff"):
                result = s.result(op, this, other)
                s.op("isnorm", result)
                s.op("print", result)
    s.op("isnorm", unsorted)
    st = s.set(one)
    s.result("rcup", one, st)
    s.result("rcap", a, interval)
    s.result("rdiff", s.tuple(one), interval)
    s.op("kind", st)
