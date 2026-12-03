---- MODULE E00026 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES x

Op1(p1, p2) == Print("m2", (CASE TRUE -> [i3 \in 1..2 |-> TRUE] [] OTHER -> [i4 \in 1..0 |-> TRUE]))

Init == x = UNION ({{{5, 4, 0}, {0}} : v5 \in {"hello", "a"}} \cup {{{5, 2}, {5, 2, 2}, {}} : v6 \in {0, 1}})

Next == (x' = x) \/ (((IF FALSE THEN {} ELSE {"hello", "q"}) \subseteq UNION {{"c"}, {"a"}, {"c", "a"}}) /\ x' = {})

Inv0 == (x = x) /\ (({5, 1} \cup {3}) \subseteq {})

Bound == Cardinality(x) < 6

====
