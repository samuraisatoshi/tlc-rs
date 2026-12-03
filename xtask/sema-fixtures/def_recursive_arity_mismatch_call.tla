---- MODULE def_recursive_arity_mismatch_call ----
RECURSIVE F(_, _)
F(a) == IF a THEN F(a, a) ELSE 1
====
