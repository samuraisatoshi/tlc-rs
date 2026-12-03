---- MODULE expr_level_let ----
VARIABLE x
a == LET b == x' IN b
c == LET d(e) == e' IN d(x)
====
