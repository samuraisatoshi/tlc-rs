---- MODULE sel_def_subexpr_bad ----
EXTENDS Naturals
a == 1 + 2
THEOREM T == TRUE BY a!3
====
