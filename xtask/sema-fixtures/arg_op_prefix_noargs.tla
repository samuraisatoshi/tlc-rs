---- MODULE arg_op_prefix_noargs ----
---- MODULE Hi ----
CONSTANT K
a \prec b == a
op(a, b) == a
====
I == INSTANCE Hi WITH K <- 1
f(g(_, _)) == g(1, 2)
b == f(I!\prec)
====
