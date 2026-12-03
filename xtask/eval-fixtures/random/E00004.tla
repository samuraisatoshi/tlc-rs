---- MODULE E00004 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES x, y, z

Op1(p1, p2) == p2

Init == x = (IF FALSE THEN "c" ELSE "c") /\ y = Head(<<0>>) /\ z = (CHOOSE v3 \in {(-1), 0} : FALSE)

Next == (x' = "" /\ y' = y /\ z' = (-z)) \/ (x' = "x y" /\ y' = y /\ z' \in DOMAIN [i4 \in 1..2 |-> 0]) \/ (\E w5 \in {3} : (((~FALSE) => (FALSE \/ TRUE)) /\ x' = "c" /\ y' = (-w5) /\ z' = Print("m3", z)))

Inv0 == (x = x) /\ ([a |-> y, b |-> y, c |-> TRUE] \in {v6 \in {[a |-> 2, b |-> 4, c |-> TRUE], [a |-> 3, b |-> 4, c |-> TRUE], [a |-> 0, b |-> 3, c |-> TRUE]} : TRUE})

Inv1 == (x = x) /\ ([c |-> y] \in [c: {1}])

Inv2 == (ENABLED Next) \/ TRUE

Bound == Len(x) < 6 /\ (y < 1000 /\ y > -1000) /\ (z < 1000 /\ z > -1000)

====
