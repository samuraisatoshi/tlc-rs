---- MODULE def_recursive_decl_defined_twice ----
RECURSIVE F(_)
F(a) == a
F(a) == a
====
