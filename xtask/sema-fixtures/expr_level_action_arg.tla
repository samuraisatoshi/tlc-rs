---- MODULE expr_level_action_arg ----
VARIABLE x
f(a) == a
g == f(x')
h == [f(x')]_x
====
