---- MODULE M ----
x == IF a THEN b ELSE c
y == CASE p -> 1 [] q -> 2 [] OTHER -> 3
z == LET d == 1 IN d
====
