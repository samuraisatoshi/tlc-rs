---- MODULE def_recursive_wrong_level ----
RECURSIVE F(_)
G == LET F(a) == a IN 1
====
