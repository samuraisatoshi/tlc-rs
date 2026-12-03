---- MODULE E00039 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES x, y

Op1(p1) == (Cardinality({(-2)}) - (1 + 4))

Op2(p2) == {}

Init == x = Len((<<2, 4, 7>> \o <<2>>)) /\ y = Append(Append(<<[i3 \in 1..0 |-> "b"], [i4 \in 1..3 |-> "hello"], [i5 \in 1..1 |-> "a"]>>, [i6 \in 1..3 |-> "b"]), ([i7 \in 1..3 |-> "b"] @@ 0 :> "hello"))

Next == (([[a |-> FALSE, c |-> "q"] EXCEPT !.c = "c"] \in (IF FALSE THEN {[a |-> FALSE, c |-> "b"]} ELSE {[a |-> FALSE, c |-> ""]})) /\ x' = (Cardinality({TRUE, FALSE}) - x) /\ y' = y)

Inv0 == (x = x) /\ ((<<2, 0, 7>> \in Seq({0})) /\ ({} \in {}))

Inv1 == (ENABLED Next) \/ TRUE

Bound == (x < 1000 /\ x > -1000) /\ Len(y) < 5

====
