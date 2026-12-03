---- MODULE sel_let ----
EXTENDS Naturals
a == LET b == 1 IN b + 1
c == a!1
d == a!2
====
