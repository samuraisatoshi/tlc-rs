---- MODULE def_recursive_function_colon_cycle ----
RECURSIVE f
f[x \in {1}] == f!:[x']
====
