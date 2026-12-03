---- MODULE def_param_op_lambda ----
f(g(_)) == g(1)
i == f(LAMBDA a : a)
j == f(LAMBDA a, b : a)
====
