---- MODULE E00014 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES y, x, z

Init == y = [{1, 2} -> {"q", "x y"}] /\ x = SelectSeq(<<1>>, LAMBDA q1: TRUE) /\ z = {{3} : v2 \in {}}

Next == (([i3 \in 1..0 |-> i3] \in [{} -> {0}]) /\ y' = y /\ x' \in ({} \ {}) /\ z' = SUBSET {5, 3}) \/ (y' = y /\ x' = x /\ z' = z)

Inv0 == (y = y) /\ (({} \in z) /\ TRUE)

Inv1 == (y = y) /\ ((CASE FALSE -> x [] OTHER -> x) \in {x})

Bound == Cardinality(y) < 6 /\ Len(x) < 5 /\ Cardinality(z) < 6

====
