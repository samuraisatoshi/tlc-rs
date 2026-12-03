---- MODULE def_let_multiple ----
EXTENDS Naturals
f == LET a == 1
 b(c) == c
 d[e \in {1}] == e IN a + b(a)
====
