---- MODULE def_recursive_function_in_let_ok ----
a == LET RECURSIVE f(_)
 f[x \in {1}] == x IN 1
====
