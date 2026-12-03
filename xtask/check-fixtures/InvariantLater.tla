---- MODULE InvariantLater ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == x = 0
Next == x' = x + 1
Inv == x < 3
====
