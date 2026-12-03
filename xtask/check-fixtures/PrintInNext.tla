---- MODULE PrintInNext ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == x = 0
Next == x' = x + 1 /\ PrintT(<<"next", x>>)
Inv == x < 3
====
