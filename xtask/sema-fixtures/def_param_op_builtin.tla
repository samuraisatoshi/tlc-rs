---- MODULE def_param_op_builtin ----
f(g(_, _)) == g(1, 2)
i == f(\in)
j == f(=)
k == f(/\)
====
