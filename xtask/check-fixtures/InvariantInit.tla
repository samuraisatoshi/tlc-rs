---- MODULE InvariantInit ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == x \in 0..2
Next == x' = x
Inv == x < 2
====
