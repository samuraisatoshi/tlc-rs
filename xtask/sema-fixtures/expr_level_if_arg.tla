---- MODULE expr_level_if_arg ----
VARIABLE x
a == IF x' = 1 THEN 1 ELSE 2
b == IF TRUE THEN x' ELSE x
====
