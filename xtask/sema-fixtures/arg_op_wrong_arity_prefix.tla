---- MODULE arg_op_wrong_arity_prefix ----
f(g(_, _)) == g(1, 2)
b == f( -. )
====
