---- MODULE E00035 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES y

Init == y = (IF FALSE THEN 5 ELSE 1)

Next == ((IF (LET v1 == <<(-2), 0>> IN FALSE) THEN (\A v2 \in {4, 5} : FALSE) ELSE ("c" \in STRING)) /\ UNCHANGED y) \/ ((y > Len(<<>>)) /\ y' = (y * y)) \/ (y' \in (LET v3 == [i4 \in 1..0 |-> 5] IN {2, 0}))

Bound == (y < 1000 /\ y > -1000)

====
