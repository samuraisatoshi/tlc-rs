---- MODULE sel_recursive_inside_def_ok ----
RECURSIVE F(_)
F(x) == IF x THEN F(x) ELSE 1
G == F(TRUE)!1
====
