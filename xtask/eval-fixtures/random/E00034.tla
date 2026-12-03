---- MODULE E00034 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES y, z, x

Op1(p1, p2) == [i3 \in 1..2 |-> p1]

Op2(p4, p5) == (\A v6 \in (p5 \ p5) : (v6 < v6))

Init == y = "hello" /\ z = <<>> /\ x = {v7 \in {} : v7}

Next == (y' = ToString([c |-> 2147483647]) /\ z' \in {<<>> : v8 \in {v9 : v9 \in {4, 4, 4}}} /\ x' = x)

Inv0 == (y = y) /\ ((IF FALSE THEN 0 ELSE 1) > (-2))

Bound == Len(y) < 6 /\ Len(z) < 5 /\ Cardinality(x) < 6

====
