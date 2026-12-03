---- MODULE def_let_op_arg ----
f == LET g(a) == a IN LET h(i(_)) == i(1) IN h(g)
====
