---- MODULE E00025 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES x, z

Init == x = ({1, 5} \in {{5, 4, 3}, {1}, {0, 1}}) /\ z = {}

Next == (x /\ x' = (IF x THEN x ELSE x) /\ z' \in {v1 \in {} : x})

Inv0 == (ENABLED Next) \/ TRUE

Bound == Cardinality(z) < 6

====
