---- MODULE sel_def_subexpr_opargs ----
EXTENDS Naturals
a(x, y) == x + y
THEOREM T == TRUE BY a!1
====
