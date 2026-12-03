---- MODULE Diamond ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == x = 0
Next == \/ x = 0 /\ x' \in {1, 2}
        \/ x \in {1, 2} /\ x' = 3
        \/ x = 3 /\ UNCHANGED x
Inv == x \in 0..3
====
