---- MODULE E00028 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES z, y, x

Init == z = (<<{}, {}, {"a", "q", "c"}>> \o <<>>) /\ y = {v1 \in {} : FALSE} /\ x = "q"

Next == ((([i2 \in 1..1 |-> TRUE] @@ 4 :> TRUE) = [i3 \in 1..0 |-> FALSE]) /\ UNCHANGED z /\ y' = {<<5, 3, 5>>, <<4>>, <<3, 3>>} /\ x' = x)

Inv0 == (z = z) /\ (({TRUE, TRUE, TRUE} \cap {FALSE}) \subseteq {TRUE, FALSE, TRUE})

Bound == Len(z) < 5 /\ Cardinality(y) < 6 /\ Len(x) < 6

====
