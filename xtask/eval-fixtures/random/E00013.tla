---- MODULE E00013 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES z, x

Init == z = {{FALSE}, {FALSE}, {FALSE}} /\ x = (CASE ((-1) <= 2) -> [b |-> "x y"] [] OTHER -> (IF TRUE THEN [b |-> "q"] ELSE [b |-> "x y"]))

Next == (z' = {v1 \in {v2 \in z : FALSE} : (\A v3 \in {} : TRUE)} /\ x' = [[x EXCEPT !.b = "b"] EXCEPT !.b = ToString(3)])

Inv0 == (z = z) /\ (Print("m0", "c") \in STRING)

Inv1 == (z = z) /\ ((0 * 3) > (5 * 3))

Bound == Cardinality(z) < 6

vars == <<z, x>>

Spec == Init /\ [][Next]_vars

====
