---- MODULE arg_op_prefix_args_unary ----
---- MODULE Hi ----
CONSTANT K
a \prec b == a
op(a, b) == a
====
I(p) == INSTANCE Hi WITH K <- p
f(g(_)) == g(1)
b == f(I(1)!\prec)
====
