---- MODULE E00023 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES x

Init == x = (1 * 0)

Next == (((LET v1 == <<>> IN x) > (CASE TRUE -> x [] OTHER -> x)) /\ x' = (x - x)) \/ (((x - x) \in (IF TRUE THEN {2} ELSE {2})) /\ UNCHANGED x)

Inv0 == (x = x) /\ ((LET v2 == x IN x) \in {x})

Bound == (x < 1000 /\ x > -1000)

====
