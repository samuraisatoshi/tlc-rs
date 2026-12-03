---- MODULE expr_level_domain_arg ----
VARIABLE x
a == DOMAIN x'
b == [y \in {x'} |-> 1]
====
