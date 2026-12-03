---- MODULE E00003 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES z

Init == z = ((-1) - 4)

Next == (((z * z) # (z + z)) /\ z' = (LET v1 == [i2 \in 1..3 |-> TRUE] IN z)) \/ (\E w3 \in {2, 3} : ((CASE TRUE -> (w3 < z) [] OTHER -> (IF TRUE THEN FALSE ELSE FALSE)) /\ z' = w3))

Inv0 == (z = z) /\ (CASE (TRUE \in BOOLEAN) -> (z > z) [] OTHER -> (IF TRUE THEN FALSE ELSE TRUE))

Bound == (z < 1000 /\ z > -1000)

====
