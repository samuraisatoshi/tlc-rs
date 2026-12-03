---- MODULE StateConstraintInvariant ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == x = 0
Next == x' = x + 1
Bound == x < 4
Inv == x < 4
====
