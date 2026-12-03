---- MODULE sel_quantifier_bound_args_wrong ----
a == \E x \in {1} : x = 1
b == a!(1, 2)
====
