---- MODULE E00038 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES z

Op1(p1) == <<>>

Init == z = [a |-> "x y", c |-> [i2 \in 1..3 |-> i2]]

Next == (\E w3 \in {0, 3} : (([i4 \in 1..0 |-> TRUE] \in {[i6 \in 1..0 |-> TRUE] : v5 \in {3}}) /\ z' = z))

Inv0 == (z = z) /\ ((LET v7 == {0, 3, 0} IN 5) > (5 * 1))

Bound == TRUE

vars == <<z>>

Spec == Init /\ [][Next]_vars

====
