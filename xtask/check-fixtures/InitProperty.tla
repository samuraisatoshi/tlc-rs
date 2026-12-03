---- MODULE InitProperty ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == x \in 0..2
Next == x' = x
Pred == x > 0
Inv == x < 10
====
