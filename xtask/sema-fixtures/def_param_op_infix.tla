---- MODULE def_param_op_infix ----
EXTENDS Naturals
f(g(_, _)) == g(1, 2)
i == f( + )
j == f(\cup)
====
