---- MODULE expr_enabled ----
VARIABLE x
a == ENABLED (x' = 1)
b == ENABLED TRUE
c == ENABLED <<x' = 1>>_x
====
