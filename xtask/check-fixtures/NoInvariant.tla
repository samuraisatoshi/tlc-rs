---- MODULE NoInvariant ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLES x
Init == x \in 0..2
Next == x' = (x + 1) % 3
====
