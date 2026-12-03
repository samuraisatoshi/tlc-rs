---- MODULE def_recursive_arity_mismatch_call_let ----
a == LET RECURSIVE F(_, _)
 F(x) == IF x THEN F(x, x) ELSE 1 IN 1
====
