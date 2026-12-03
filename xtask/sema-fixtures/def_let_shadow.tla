---- MODULE def_let_shadow ----
a == 1
f == LET a == 2 IN a
====
