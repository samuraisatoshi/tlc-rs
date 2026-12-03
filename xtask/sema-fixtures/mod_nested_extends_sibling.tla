---- MODULE mod_nested_extends_sibling ----
---- MODULE A ----
f == 1
====
---- MODULE B ----
EXTENDS A
g == f
====

====
