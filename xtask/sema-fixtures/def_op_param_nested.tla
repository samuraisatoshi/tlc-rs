---- MODULE def_op_param_nested ----
f(g(_)) == LET h(a) == g(a) IN h(1)
====
