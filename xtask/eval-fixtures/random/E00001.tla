---- MODULE E00001 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES x

Init == x = [[a |-> "c", b |-> {5, 3, 2}] EXCEPT !.a = ""]

Next == (x' = (IF (4 >= 3) THEN [a |-> "", b |-> {4, 0, 0}] ELSE [x EXCEPT !.b = {4, 2}])) \/ (((LET v1 == [i2 \in 1..2 |-> 0] IN 0) <= (4 + 0)) /\ x' = x) \/ ((Cardinality({}) <= (2 - 2)) /\ x' = x)

Inv0 == (x = x) /\ ("x y" \in STRING)

Bound == TRUE

====
