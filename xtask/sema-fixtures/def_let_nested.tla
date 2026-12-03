---- MODULE def_let_nested ----
f == LET a == 1 IN LET b == a IN LET c == b IN c
====
