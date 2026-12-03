---- MODULE def_function_recursive_call ----
EXTENDS Naturals
f[x \in Nat] == IF x = 0 THEN 1 ELSE f[x - 1]
====
