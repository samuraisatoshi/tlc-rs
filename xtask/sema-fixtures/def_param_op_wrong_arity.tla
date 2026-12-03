---- MODULE def_param_op_wrong_arity ----
f(g(_)) == g(1)
h(a, b) == a
i == f(h)
====
