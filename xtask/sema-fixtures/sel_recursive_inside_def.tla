---- MODULE sel_recursive_inside_def ----
RECURSIVE F(_)
F(x) == IF x THEN F(x)!1 ELSE 1
====
