---- MODULE MultiInit ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLES x, y
Init == x \in 1..4 /\ y = 0
Next == x' = x /\ y' = (y + 1) % 2
Inv == y < 2
====
