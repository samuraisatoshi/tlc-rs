---- MODULE def_recursive_in_let ----
F == LET RECURSIVE G(_)
 G(a) == IF a THEN G(a) ELSE 1 IN G(TRUE)
====
