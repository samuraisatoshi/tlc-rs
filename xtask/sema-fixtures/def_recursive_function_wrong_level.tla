---- MODULE def_recursive_function_wrong_level ----
RECURSIVE f(_)
a == LET f[x \in {1}] == x IN 1
====
