---- MODULE expr_level_state_in_const_op ----
VARIABLE x
CONSTANT C
f(a) == a'
g == f(C)
h == f(x)
====
