---- MODULE TypedModelValues ----
EXTENDS Naturals
CONSTANT P
VARIABLE x
Init == x \in P
Next == x' = x
Inv == x = 1
====
