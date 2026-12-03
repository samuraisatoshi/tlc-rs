"""As fixtures dirigidas de átomos, conjuntos e intervalos (régua de valores)."""
from value_fixtures_core import fixture


@fixture("int_basics")
def _(s):
    a, b, c = s.int(5), s.int(-3), s.int(5)
    mx, mn = s.int(2147483647), s.int(-2147483648)
    for x, y in [(a, b), (a, c), (mx, mn), (mn, mx)]:
        s.op("cmp", x, y)
        s.op("eq", x, y)
    s.op("print", mn)
    s.op("size", a)
    s.op("finite", a)
    s.op("mem", b, a)
    s.op("kind", a)
    s.op("isnorm", a)
    s.op("defined", a)


@fixture("int_errors")
def _(s):
    a, t, m = s.int(5), s.str("x"), s.mv("m")
    s.op("cmp", a, t)
    s.op("eq", a, t)
    s.op("cmp", a, m)
    s.op("eq", a, m)
    s.result("except", a, 1, a, t)
    s.result("except", a, 0, t)
    s.result("excepts", a, 0)
    s.result("excepts", a, 1, 1, a, t)


@fixture("string_order_follows_interning")
def _(s):
    b, a, c = s.str("b"), s.str("a"), s.str("c")
    s.op("cmp", a, b)
    s.op("cmp", b, a)
    st = s.set(a, b, c)
    s.op("print", st)
    s.op("elems", st)
    s.op("size", st)


@fixture("string_print_escapes")
def _(s):
    values = [s.str(t) for t in ['q"t', "back\\\\slash", "tab\\there", "nl\\nhere", "cr\\rhere", "ff\\fhere", "", "é"]]
    for v in values:
        s.op("print", v)


@fixture("string_as_tuple_of_letters")
def _(s):
    ab = s.str("ab")
    a, b = s.str("a"), s.str("b")
    t = s.tuple(a, b)
    s.op("eq", t, ab)
    s.op("eq", ab, t)
    s.op("cmp", t, ab)
    s.result("totuple", ab)
    s.result("totuple", s.str(""))


@fixture("model_values_typed_and_untyped")
def _(s):
    plain, other, p1, p2, q1, short = s.mv("m1"), s.mv("m2"), s.mv("p_a"), s.mv("p_b"), s.mv("q_c"), s.mv("p_")
    five, text = s.int(5), s.str("s")
    for x, y in [(plain, other), (plain, plain), (p1, p2), (p1, q1), (p1, plain), (plain, p1), (short, p1)]:
        s.op("eq", x, y)
        s.op("cmp", x, y)
    for typed in (p1, plain):
        s.op("eq", typed, five)
        s.op("eq", five, typed)
        s.op("eq", text, typed)
    s.op("mem", five, p1)
    s.op("size", p1)
    s.op("finite", plain)
    s.result("except", p1, 1, five, text)


@fixture("model_compared_with_other_kinds")
def _(s):
    m, i, t, b = s.mv("m"), s.int(1), s.str("a"), s.bool(True)
    st = s.set(i)
    tp = s.tuple(i)
    for other in (i, t, b, st, tp):
        s.op("cmp", m, other)
        s.op("cmp", other, m)


@fixture("bool_and_undef")
def _(s):
    t, f, u, i = s.bool(True), s.bool(False), s.undef(), s.int(1)
    s.op("cmp", t, f)
    s.op("eq", t, t)
    s.op("eq", t, i)
    s.op("cmp", f, i)
    s.op("cmp", u, u)
    s.op("cmp", u, i)
    s.op("eq", u, i)
    s.op("print", u)
    s.op("defined", u)
    s.op("size", u)
    s.op("finite", u)
    s.op("mem", i, u)
    s.op("size", t)
    s.op("mem", i, t)


@fixture("set_normalizes_in_place_and_aliases")
def _(s):
    one, two, three = s.int(1), s.int(2), s.int(3)
    st = s.set(three, one, two, one)
    alias = st
    s.op("isnorm", st)
    s.op("mem", two, st)
    s.op("elems", st)
    s.op("isnorm", alias)
    s.op("elems", alias)
    s.op("size", st)
    s.op("print", st)


@fixture("set_member_binary_search_on_a_wrongly_normalized_set")
def _(s):
    one, two, three = s.int(1), s.int(2), s.int(3)
    wrong = s.set(three, one, two, normalized=True)
    s.op("isnorm", wrong)
    for x in (one, two, three):
        s.op("mem", x, wrong)
    s.op("print", wrong)


@fixture("set_with_mixed_kinds_fails_to_normalize")
def _(s):
    one, a = s.int(1), s.str("a")
    st = s.set(one, a)
    s.op("print", st)
    s.op("isnorm", st)
    s.op("size", st)
    s.op("elems", st)
    s.op("mem", one, st)
    s.op("mem", a, st)


@fixture("set_compare_and_equals_across_kinds")
def _(s):
    one, two, three = s.int(1), s.int(2), s.int(3)
    st = s.set(one, two, three)
    iv = s.interval(1, 3)
    empty, empty_iv = s.set(), s.interval(3, 1)
    for x, y in [(st, iv), (iv, st), (empty, empty_iv), (empty_iv, empty), (st, empty), (iv, empty_iv)]:
        s.op("eq", x, y)
        s.op("cmp", x, y)
    s.op("eq", st, one)
    s.op("cmp", st, one)
    s.op("eq", st, s.mv("m"))
    s.op("cmp", st, s.mv("p_a"))


@fixture("set_of_sets_deep_normalize")
def _(s):
    one, two = s.int(1), s.int(2)
    inner1, inner2 = s.set(two, one), s.set(one)
    outer = s.set(inner1, inner2)
    s.op("isnorm", inner1)
    s.op("deepnorm", outer)
    s.op("isnorm", inner1)
    s.op("print", outer)
    s.op("size", outer)


@fixture("interval_basics")
def _(s):
    iv, empty = s.interval(2, 5), s.interval(5, 2)
    for x in (s.int(1), s.int(2), s.int(5), s.int(6)):
        s.op("mem", x, iv)
    s.op("size", iv)
    s.op("size", empty)
    s.op("print", iv)
    s.op("print", empty)
    s.op("elems", iv)
    s.op("elems", empty)
    s.op("eq", empty, s.interval(10, 3))
    s.op("cmp", iv, s.interval(3, 6))
    s.op("cmp", iv, s.interval(3, 5))
    s.op("kind", iv)
    s.result("tosetenum", iv)


@fixture("interval_member_errors")
def _(s):
    iv, empty = s.interval(1, 3), s.interval(3, 1)
    text, m, typed = s.str("a"), s.mv("m"), s.mv("p_a")
    for elem in (text, m, typed):
        s.op("mem", elem, iv)
        s.op("mem", elem, empty)


@fixture("interval_size_overflow")
def _(s):
    wide = s.interval(-2147483648, 2147483647)
    s.op("size", wide)
    s.op("print", wide)
    s.result("tosetenum", wide)
    s.op("cmp", wide, s.interval(1, 2))
