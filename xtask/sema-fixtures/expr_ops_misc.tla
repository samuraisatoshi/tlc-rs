---- MODULE expr_ops_misc ----
EXTENDS TLC
a == DOMAIN [x \in {1} |-> 1]
b == 1 :> 2
c == 1 \o 2
====
