---- MODULE def_recursive_two ----
RECURSIVE F(_), G(_)
F(n) == G(n)
G(n) == F(n)
====
