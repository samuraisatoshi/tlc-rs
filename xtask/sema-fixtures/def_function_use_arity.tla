---- MODULE def_function_use_arity ----
f[x \in {1}, y \in {2}] == x
g == f[1, 2]
h == f[1]
i == f[1, 2, 3]
====
