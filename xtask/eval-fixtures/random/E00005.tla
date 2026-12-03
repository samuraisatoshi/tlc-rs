---- MODULE E00005 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES z

Init == z = Print("m2", (LET v1 == UNION {} IN {{"", "c"}, {"b", "hello", "q"}, {}}))

Next == (z' = z) \/ (z' = {UNION {{"c", "b", "c"} : v2 \in {1, (-2)}}, UNION z}) \/ (FALSE /\ z' = {{v3 \in (IF TRUE THEN {} ELSE {"b"}) : ({FALSE, TRUE} \subseteq {FALSE, FALSE, TRUE})}})

Inv0 == (z = z) /\ FALSE

Inv1 == (z = z) /\ (CASE TRUE -> (FALSE \/ TRUE) [] OTHER -> (1 >= 2))

Bound == Cardinality(z) < 6

====
