---- MODULE IncompleteNext ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLES x, y
Init == x = 0 /\ y = 0
Next == x' = x + 1
Inv == x < 5
====
