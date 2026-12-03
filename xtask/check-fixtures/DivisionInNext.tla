---- MODULE DivisionInNext ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == x = 0
Next == x' = x + 1 /\ x \div (2 - x) >= 0
Inv == TRUE
====
