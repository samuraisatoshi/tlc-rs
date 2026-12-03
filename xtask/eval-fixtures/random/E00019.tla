---- MODULE E00019 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES z, x

Init == z = [i1 \in 1..1 |-> (LET v2 == (IF TRUE THEN {TRUE} ELSE {TRUE, TRUE}) IN {i1 : v3 \in {}})] /\ x = [{} -> {}]

Next == (z' = (LET v4 == (5 + (IF TRUE THEN 2 ELSE 3)) IN z) /\ x' = ({(CASE TRUE -> [i5 \in 1..2 |-> 5] [] OTHER -> [i6 \in 1..0 |-> 0])} \cap {[i7 \in 1..0 |-> 1]})) \/ (z' = (LET v8 == ToString(Print("m1", TRUE)) IN [i9 \in 1..0 |-> {(-2)}]) /\ x' \in UNION {}) \/ ((5 \in Nat) /\ z' = [i10 \in 1..1 |-> DOMAIN [i11 \in 1..1 |-> i10]] /\ x' = UNION {x})

Inv0 == (z = z) /\ (IF FALSE THEN ({2} \subseteq {2, 5, 1}) ELSE ({"x y", "x y"} \subseteq {"x y", "c"}))

Inv1 == (z = z) /\ ((3..1) \subseteq {v12 \in {0, 0} : FALSE})

Bound == Cardinality(DOMAIN z) < 5 /\ Cardinality(x) < 6

vars == <<z, x>>

Spec == Init /\ [][Next]_vars

====
