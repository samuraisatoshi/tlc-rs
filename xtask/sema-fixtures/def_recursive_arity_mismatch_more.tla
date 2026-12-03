---- MODULE def_recursive_arity_mismatch_more ----
RECURSIVE F(_)
F(a, b) == IF a THEN F(a) ELSE 1
====
