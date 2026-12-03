---- MODULE sel_def_subexpr_nested ----
EXTENDS Naturals
a == (1 + 2) * 3
THEOREM T == TRUE BY a!1!2
====
