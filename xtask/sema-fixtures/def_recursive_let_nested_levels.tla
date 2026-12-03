---- MODULE def_recursive_let_nested_levels ----
a == LET RECURSIVE f(_)
 g == LET f(y) == y IN 1
 f(x) == x IN 1
====
