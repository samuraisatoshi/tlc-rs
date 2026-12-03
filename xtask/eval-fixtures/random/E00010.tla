---- MODULE E00010 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES z, y

Init == z = (0 * 4) /\ y = (FALSE <=> TRUE)

Next == (z' = (z + z) /\ y' = (y \/ y)) \/ (z' = (z + z) /\ y' \in (IF y THEN {} ELSE {TRUE, TRUE}))

Inv0 == (z = z) /\ y

Bound == (z < 1000 /\ z > -1000)

vars == <<z, y>>

Spec == Init /\ [][Next]_vars

====
