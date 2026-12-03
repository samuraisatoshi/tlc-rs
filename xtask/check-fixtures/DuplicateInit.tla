---- MODULE DuplicateInit ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == \E i \in 1..6 : x = i % 3
Next == x' = (x + 1) % 3
Inv == x < 3
====
