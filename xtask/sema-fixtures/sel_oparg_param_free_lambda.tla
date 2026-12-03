---- MODULE sel_oparg_param_free_lambda ----
EXTENDS Naturals
h(g(_)) == g(1)
k(m(_, _)) == m(2, 3)
d(x, y) == x + y
b == k(d!1)
====
