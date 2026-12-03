---- MODULE sel_def_subexpr_app ----
EXTENDS Naturals
a(x, y) == x + y
b == a!2(1, 2)
====
