---- MODULE DivisionInConstraint ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == x = 0
Next == x' = x + 1
Bound == x \div (2 - x) < 5
Inv == TRUE
====
