---- MODULE IllegalInit ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLES x, y
Init == x = 1
Next == x' = x /\ y' = 0
Inv == TRUE
====
