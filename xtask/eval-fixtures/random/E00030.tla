---- MODULE E00030 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES y, x

Init == y = <<[i1 \in 1..1 |-> 0], [i2 \in 1..0 |-> 1]>> /\ x = {TRUE}

Next == (((3 - 4) > Cardinality({5, 2, 10})) /\ y' = <<[i3 \in 1..1 |-> 5], [i4 \in 1..0 |-> 2]>> /\ x' = UNION {})

Bound == Len(y) < 5 /\ Cardinality(x) < 6

====
