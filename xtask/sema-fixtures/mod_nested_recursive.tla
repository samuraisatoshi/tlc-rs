---- MODULE mod_nested_recursive ----
---- MODULE A ----
RECURSIVE F(_)
F(a) == a
====
INSTANCE A
b == F(1)
====
