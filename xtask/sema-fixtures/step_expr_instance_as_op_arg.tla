---- MODULE step_expr_instance_as_op_arg ----
---- MODULE Hi ----
CONSTANT K
====
I == INSTANCE Hi WITH K <- 1
f(g(_, _)) == g(1, 2)
b == f(I)
====
