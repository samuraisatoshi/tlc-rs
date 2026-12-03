---- MODULE E00032 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES x, y

Op1(p1) == [i2 \in 1..1 |-> ("b" \o "a")]

Op2(p3, p4) == [a |-> ({"hello"} \in {{"a"}, {"b"}}), b |-> (TRUE \/ TRUE), c |-> ({} \in {{0, 1}, {0, 0}})]

Init == x = (Tail(Append(<<[i5 \in 1..3 |-> TRUE], [i6 \in 1..3 |-> FALSE], [i7 \in 1..0 |-> FALSE]>>, [i8 \in 1..0 |-> FALSE])) \o (<<>> \o <<[i9 \in 1..3 |-> FALSE], [i10 \in 1..2 |-> TRUE], [i11 \in 1..2 |-> TRUE]>>)) /\ y = ("q" \o "q")

Next == (x' = x /\ y' = "hello")

Inv0 == (ENABLED Next) \/ TRUE

Bound == Len(x) < 5 /\ Len(y) < 6

vars == <<x, y>>

Spec == Init /\ [][Next]_vars

====
