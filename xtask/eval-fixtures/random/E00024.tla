---- MODULE E00024 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES z, y

Op1(p1) == (LET v2 == (IF FALSE THEN [i3 \in 1..0 |-> 1] ELSE [i4 \in 1..0 |-> 4]) IN ([i5 \in 1..2 |-> "a"] @@ 4 :> "b"))

Init == z = (FALSE \/ TRUE) /\ y = (-5)

Next == (z' = ([b |-> TRUE] \in {}) /\ y' = (y - y)) \/ (z /\ z' = z /\ y' = Cardinality({4, 2}))

Inv0 == (z = z) /\ (IF (IF z THEN z ELSE z) THEN (\A v6 \in {0} : z) ELSE (y < y))

Inv1 == (z = z) /\ TRUE

Bound == (y < 1000 /\ y > -1000)

====
