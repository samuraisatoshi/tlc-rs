---- MODULE sel_quantifier_bound_args ----
a == \E x \in {1} : x = 1
b == a!@(1)
c == a!(2)
====
