---- MODULE expr_quant_duplicate_names ----
a == \E x, x \in {1} : TRUE
b == \E x \in {1}, x \in {2} : TRUE
====
