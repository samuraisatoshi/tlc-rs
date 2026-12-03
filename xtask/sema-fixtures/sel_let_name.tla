---- MODULE sel_let_name ----
EXTENDS Naturals
a == LET b == 1 IN b + 1
c == a!b
d == a!zzz
====
