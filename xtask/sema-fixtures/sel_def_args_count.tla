---- MODULE sel_def_args_count ----
EXTENDS Naturals
a(x, y) == x + y
b == a!1
c == a!1(2)
d == a(1)!2
====
