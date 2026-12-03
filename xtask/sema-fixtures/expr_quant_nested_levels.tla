---- MODULE expr_quant_nested_levels ----
VARIABLE v
a == \E x \in {1} : v' = x
b == \A x \in {1} : v = x
====
