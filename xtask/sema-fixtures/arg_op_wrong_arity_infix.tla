---- MODULE arg_op_wrong_arity_infix ----
EXTENDS Naturals
f(g(_)) == g(1)
b == f( + )
====
