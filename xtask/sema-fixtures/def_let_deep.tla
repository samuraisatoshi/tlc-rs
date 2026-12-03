---- MODULE def_let_deep ----
f == LET a == 1 IN LET a == 1 IN LET a == 1 IN LET a == 1 IN LET a == 1 IN LET a == 1 IN LET a == 1 IN LET a == 1 IN LET a == 1 IN LET a == 1 IN LET a == 1 IN LET a == 1 IN a
====
