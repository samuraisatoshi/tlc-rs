---- MODULE arg_op_wrong_arity_name ----
f(g(_)) == g(1)
h(a, b) == a
b == f(h)
====
