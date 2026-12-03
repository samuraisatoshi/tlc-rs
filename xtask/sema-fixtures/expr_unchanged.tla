---- MODULE expr_unchanged ----
EXTENDS Naturals
VARIABLES x, y
a == UNCHANGED x
b == UNCHANGED <<x, y>>
c == UNCHANGED 1
d == UNCHANGED (x + 1)
====
