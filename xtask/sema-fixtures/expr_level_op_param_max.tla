---- MODULE expr_level_op_param_max ----
VARIABLE x
f(g(_)) == g(x')
h(a) == a
i == f(h)
====
