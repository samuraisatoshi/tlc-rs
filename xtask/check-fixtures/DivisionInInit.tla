---- MODULE DivisionInInit ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == x = 1 \div 0
Next == x' = x
Inv == TRUE
====
