---- MODULE expr_case ----
a == CASE TRUE -> 1 [] FALSE -> 2
b == CASE TRUE -> 1 [] OTHER -> 2
c == CASE TRUE -> 1
====
