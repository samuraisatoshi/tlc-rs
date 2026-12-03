---- MODULE arg_op_prefix_args ----
---- MODULE Hi ----
CONSTANT K
a \prec b == a
op(a, b) == a
====
I(p) == INSTANCE Hi WITH K <- p
f(g(_, _)) == g(1, 2)
b == f(I(1)!\prec)
====
