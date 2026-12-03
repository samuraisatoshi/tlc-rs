---- MODULE def_let_duplicate ----
f == LET a == 1
 a == 2 IN a
====
