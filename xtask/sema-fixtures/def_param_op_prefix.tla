---- MODULE def_param_op_prefix ----
EXTENDS Integers
f(g(_)) == g(1)
i == f( - )
j == f( ~ )
====
