---- MODULE PrintInInit ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == x \in 1..3 /\ PrintT(<<"init", x>>)
Next == x' = x + 1 /\ x < 3
Inv == x < 4
====
