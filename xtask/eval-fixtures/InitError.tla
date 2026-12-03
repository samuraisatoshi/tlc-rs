---- MODULE InitError ----
EXTENDS Naturals
VARIABLE x
Init == x = CHOOSE v \in {} : TRUE
Next == x' = x
====
