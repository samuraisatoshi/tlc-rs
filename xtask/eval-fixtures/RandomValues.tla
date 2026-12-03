---- MODULE RandomValues ----
EXTENDS Integers, TLC, Randomization
VARIABLES a, b, c
Init == /\ a = RandomElement(1..1000)
        /\ b \in RandomSubset(3, 1..50)
        /\ c \in RandomSubset(2, [1..3 -> 0..4])
Next == /\ a' = RandomElement({1, 5, 9, 12})
        /\ UNCHANGED <<b, c>>
====
