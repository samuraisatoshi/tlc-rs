---- MODULE E00011 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES y

Init == y = {}

Next == ((\A v1 \in ({"a", "q", "b"} \cap {"x y", "q"}) : (TRUE /\ FALSE)) /\ y' \in {{[b |-> FALSE], [b |-> TRUE], [b |-> TRUE]}})

Inv0 == (y = y) /\ ((0 * 5) \in Nat)

Inv1 == (y = y) /\ ({"a", "", "hello"} \in {{"x y"}, {"a", "hello", "hello"}})

Inv2 == (ENABLED Next) \/ TRUE

Bound == Cardinality(y) < 6

vars == <<y>>

Spec == Init /\ [][Next]_vars

====
