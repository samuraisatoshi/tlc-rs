---- MODULE arg_op_expr_for_op_param ----
f(g(_)) == g(1)
b == f(1)
c == f(TRUE /\ FALSE)
====
