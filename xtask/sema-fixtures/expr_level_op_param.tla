---- MODULE expr_level_op_param ----
VARIABLE x
f(g(_)) == g(1)
h(a) == a'
i == f(h)
j(a) == [a]_x
k == f(j)
====
