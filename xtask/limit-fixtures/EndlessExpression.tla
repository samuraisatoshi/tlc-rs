---- MODULE EndlessExpression ----
EXTENDS Naturals
VARIABLE x
Init == /\ x = 0
        /\ \E y \in 1..2000000000 : y < 0
Next == x' = x
====
