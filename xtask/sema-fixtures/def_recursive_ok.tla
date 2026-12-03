---- MODULE def_recursive_ok ----
EXTENDS Naturals
RECURSIVE F(_)
F(n) == IF n = 0 THEN 1 ELSE n * F(n - 1)
====
