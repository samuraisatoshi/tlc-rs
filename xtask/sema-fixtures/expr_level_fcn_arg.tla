---- MODULE expr_level_fcn_arg ----
VARIABLE x
f == [y \in {1} |-> y]
a == f[x']
b == f[[]x]
====
