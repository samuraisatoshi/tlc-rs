---- MODULE Terse ----
EXTENDS Naturals
VARIABLES v, x
Init == v = SUBSET (1..3) /\ x = 0
Next == v' = v /\ x' = x + 1
Inv == x < 1
====
