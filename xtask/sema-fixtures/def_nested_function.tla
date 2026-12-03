---- MODULE def_nested_function ----
f[x \in {1}] == [y \in {x} |-> f[y]]
====
