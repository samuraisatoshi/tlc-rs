"""As fixtures dirigidas de tuplas, registros, funções, conversões e formatação (régua de valores)."""
from value_fixtures_core import fixture


@fixture("tuple_basics")
def _(s):
    a, b = s.int(1), s.str("x")
    t = s.tuple(a, b)
    s.op("print", t)
    s.op("size", t)
    s.op("kind", t)
    s.result("apply", t, a)
    s.result("apply", t, s.int(2))
    s.result("apply", t, s.int(3))
    s.result("apply", t, b)
    s.result("select", t, s.int(3))
    s.result("select", t, b)
    s.result("applyargs", t, a, a)
    s.result("applyargs", t, a)
    s.result("domain", t)
    s.op("mem", a, t)
    s.op("cmp", t, s.tuple(a))
    s.op("eq", t, s.tuple(a, b))
    s.op("eq", s.tuple(), s.rec())
    s.op("eq", s.tuple(), s.fcn())


@fixture("tuple_except")
def _(s):
    a, b, c = s.int(1), s.int(2), s.str("z")
    t = s.tuple(a, b)
    s.result("except", t, 1, b, c)
    s.result("except", t, 0, c)
    s.result("except", t, 1, s.int(5), c)
    s.result("except", t, 1, c, a)
    s.result("except", t, 1, c, a)
    s.result("except", t, 2, a, a, c)
    s.result("excepts", t, 2, 1, a, c, 1, b, c)


@fixture("tuple_equals_function_of_one_to_n")
def _(s):
    a, b = s.str("a"), s.str("b")
    t = s.tuple(a, b)
    i1, i2 = s.int(1), s.int(2)
    f = s.fcni(1, a, b)
    g = s.fcn(i2, b, i1, a)
    h = s.fcni(0, a, b)
    for x, y in [(t, f), (f, t), (t, g), (g, t), (t, h), (f, g), (g, f), (f, h)]:
        s.op("eq", x, y)
        s.op("cmp", x, y)
    s.result("totuple", g)
    s.result("totuple", h)
    s.result("tofcn", t)


@fixture("record_normalizes_by_internation_order")
def _(s):
    one, two = s.int(1), s.int(2)
    r = s.rec("zeta", one, "alpha", two, "mid", one)
    s.op("isnorm", r)
    s.op("print", r)
    s.op("isnorm", r)
    s.op("size", r)
    s.result("domain", r)
    s.result("apply", r, s.str("alpha"))
    s.result("apply", r, s.str("nope"))
    s.result("apply", r, one)
    s.result("select", r, s.str("nope"))
    s.result("select", r, one)


@fixture("record_duplicate_field_name")
def _(s):
    one = s.int(1)
    r = s.rec("a", one, "b", one, "a", one)
    s.op("print", r)
    s.op("size", r)
    s.op("norm", r)
    s.op("eq", r, r)
    r2 = s.rec("a", one, "a", one)
    s.op("print", r2)


@fixture("record_compare_and_convert")
def _(s):
    one, two = s.int(1), s.int(2)
    r1, r2 = s.rec("a", one, "b", two), s.rec("b", two, "a", one)
    s.op("eq", r1, r2)
    s.op("cmp", r1, r2)
    s.op("cmp", r1, s.rec("a", one))
    s.op("eq", s.rec(), s.tuple())
    s.op("eq", r1, one)
    s.op("cmp", r1, one)
    s.op("eq", r1, s.mv("m"))
    s.result("tofcn", r1)
    f = s.fcn(s.str("a"), one, s.str("b"), two)
    s.op("eq", r1, f)
    s.op("eq", f, r1)
    s.result("torcd", f)
    s.result("torcd", s.fcni(1, one))
    s.result("totuple", s.rec())


@fixture("record_except_and_warning")
def _(s):
    one, two, name = s.int(1), s.int(2), s.str("a")
    r = s.rec("a", one, "b", two)
    s.result("except", r, 1, name, two)
    s.result("except", r, 1, s.str("zz"), two)
    s.result("except", r, 1, one, two)
    s.result("except", r, 1, one, two)
    s.result("except", r, 2, name, name, two)
    nr = s.rec("a", one, "b", two, normalized=True)
    s.result("except", nr, 1, name, two)


@fixture("function_basics")
def _(s):
    a, b, c = s.str("a"), s.str("b"), s.int(7)
    f = s.fcn(a, c, b, c)
    s.op("print", f)
    s.op("size", f)
    s.result("apply", f, a)
    s.result("apply", f, s.str("z"))
    s.result("apply", f, c)
    s.result("select", f, c)
    s.result("applyargs", f, a)
    s.result("applyargs", f, a, b)
    s.result("domain", f)
    s.op("mem", a, f)
    s.op("kind", f)


@fixture("function_print_shapes")
def _(s):
    one, two = s.int(1), s.int(2)
    s.op("print", s.fcn())
    s.op("print", s.fcni(1))
    s.op("print", s.fcni(1, one, two))
    s.op("print", s.fcni(0, one, two))
    s.op("print", s.fcn(s.int(2), one, s.int(1), two))
    s.op("print", s.fcn(s.str("a"), one))
    s.op("print", s.fcn(s.str("WF_a"), one))
    s.op("print", s.fcn(s.str("a b"), one))
    s.op("print", s.fcn(s.str("_"), one))
    s.op("print", s.fcn(s.str("é1"), one))
    s.op("print", s.fcn(s.int(5), one, s.str("x"), two))


@fixture("function_duplicate_domain")
def _(s):
    one, two = s.int(1), s.int(2)
    f = s.fcn(one, two, one, two, one, one)
    s.op("print", f)
    s.op("size", f)
    s.op("norm", f)
    s.op("eq", f, f)


@fixture("function_equals_and_compare_shapes")
def _(s):
    one, two, three = s.int(1), s.int(2), s.int(3)
    a, b = s.str("a"), s.str("b")
    fi = s.fcni(1, a, b)
    fl = s.fcn(one, a, two, b)
    fm = s.fcn(a, one, b, two)
    fz = s.fcni(5, a, b)
    fs = s.fcn(three, a, two, b)
    values = [fi, fl, fm, fz, fs]
    for i, x in enumerate(values):
        for y in values[i:]:
            s.op("eq", x, y)
            s.op("cmp", x, y)


@fixture("function_except")
def _(s):
    one, two, three = s.int(1), s.int(2), s.int(3)
    a = s.str("a")
    f = s.fcn(one, a, two, a)
    s.result("except", f, 1, two, three)
    s.result("except", f, 1, s.int(9), three)
    s.result("except", f, 0, three)
    s.result("except", f, 2, one, two, three)
    fi = s.fcni(1, a, a)
    s.result("except", fi, 1, two, three)
    s.result("except", fi, 1, s.int(9), three)
    s.result("except", fi, 1, a, three)


@fixture("function_except_over_interval_not_starting_at_one")
def _(s):
    a, b = s.str("a"), s.str("b")
    fi = s.fcni(3, a, a, a)
    s.result("except", fi, 1, s.int(3), b)
    s.result("except", fi, 1, s.int(4), b)
    s.result("except", fi, 1, s.int(5), b)
    s.result("except", s.fcni(0, a, a), 1, s.int(1), b)


@fixture("select_path_and_apply_errors")
def _(s):
    one, two = s.int(1), s.int(2)
    t = s.tuple(s.tuple(one, two), s.rec("a", one))
    s.result("selectpath", t, one, two)
    s.result("selectpath", t, s.int(2), s.str("a"))
    s.result("selectpath", t, one, s.int(7))
    s.result("selectpath", t, one, two, one)
    s.result("selectpath", s.int(5), one)
    s.result("apply", s.int(5), one)
    s.result("domain", s.set())


@fixture("conversions")
def _(s):
    one, two = s.int(1), s.int(2)
    items = [s.int(1), s.set(one), s.interval(1, 2), s.tuple(one, two), s.rec("a", one), s.fcni(1, one), s.fcn(s.str("a"), one),
             s.str("hi"), s.mv("m"), s.bool(True), s.undef(), s.set(), s.tuple(), s.rec(), s.fcn()]
    for kind in ("tosetenum", "totuple", "torcd", "tofcn"):
        for item in items:
            s.result(kind, item)


@fixture("deep_nesting_and_defined")
def _(s):
    one, u = s.int(1), s.undef()
    deep = s.tuple(s.set(s.tuple(one, one)), s.rec("a", s.fcni(1, one, u)))
    s.op("defined", deep)
    s.op("print", deep)
    s.op("deepnorm", deep)
    s.op("isnorm", deep)
    s.op("kind", deep)


@fixture("warnings_are_deduplicated_by_text")
def _(s):
    one, two, name = s.int(1), s.int(2), s.str("a")
    t = s.tuple(one, two)
    r = s.rec("a", one)
    for _ in range(3):
        s.result("except", t, 1, name, one)
    s.result("except", t, 1, s.str("b"), one)
    for _ in range(2):
        s.result("except", r, 1, one, two)
    s.result("except", r, 1, two, two)


@fixture("pprtext")
def _(s):
    texts = [
        "{1, 2, 3}", "<<1, 2>>", "[a |-> 1, b |-> 2]", "(1 :> 2 @@ 3 :> 4)", "SUBSET {1, 2}", "1..5", '"a string"', "TRUE", "m1",
        "{" + ", ".join(str(n) for n in range(1000, 1040)) + "}",
        "<<" + ", ".join('"value number %d"' % n for n in range(12)) + ">>",
        "[" + ", ".join('field%d |-> "value number %d"' % (n, n) for n in range(10)) + "]",
        "(" + " @@ ".join('"key number %d" :> <<%d, %d>>' % (n, n, n * 2) for n in range(8)) + ")",
        "{{1, 2, 3}, {" + ", ".join(str(n) for n in range(2000, 2030)) + "}}",
        "[a |-> {" + ", ".join(str(n) for n in range(3000, 3030)) + "}, b |-> 1]",
        "SUBSET {" + ", ".join(str(n) for n in range(4000, 4030)) + "}",
        "{1, 2} extra", "{1,", "[a |-> ]", "(1 :> )", "", " {1}", '{"a\\"b"}', "-5", "-", "{-1, -22}", "<<>>", "{ }", "1..", "12..34",
    ]
    for text in texts:
        s.add("pprtext", text.replace("\\", "\\\\"), 80)
    for width in (10, 20, 40):
        s.add("pprtext", "{" + ", ".join(str(n) for n in range(100, 125)) + "}", width)
