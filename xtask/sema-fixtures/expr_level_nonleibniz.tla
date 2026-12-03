---- MODULE expr_level_nonleibniz ----
VARIABLE x
f(a) == ENABLED a
g(h(_)) == h(1)
i == g(f)
====
