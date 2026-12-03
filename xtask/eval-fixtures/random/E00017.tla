---- MODULE E00017 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES x, z

Op1(p1) == (\A v2 \in {"c" : v3 \in {}} : (TRUE <=> FALSE))

Init == x = {[i5 \in 1..1 |-> FALSE] : v4 \in ({1, 1, 2} \cup {1, 4, 0})} /\ z = Len((IF FALSE THEN <<>> ELSE <<0>>))

Next == ((z > (z - z)) /\ x' = {[i6 \in 1..3 |-> TRUE]} /\ z' = 5) \/ (\E w7 \in {2, 1} : ((LET v10 == (z + w7) IN (<<FALSE, TRUE>> # <<FALSE>>)) /\ x' = {v8 \in (x \cup x) : ({TRUE, TRUE} # {TRUE})} /\ z' \in (IF (CASE TRUE -> TRUE [] OTHER -> FALSE) THEN {z : v9 \in {3, 2, 1}} ELSE UNION {{100, 0, 5}})))

Inv0 == (x = x) /\ (\E v11 \in UNION {{"a", "hello", "hello"}, {"x y", "a"}, {}} : (CASE FALSE -> TRUE [] OTHER -> TRUE))

Bound == Cardinality(x) < 6 /\ (z < 1000 /\ z > -1000)

====
