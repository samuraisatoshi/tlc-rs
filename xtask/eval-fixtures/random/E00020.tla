---- MODULE E00020 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES y, x, z

Op1(p1) == UNION (IF TRUE THEN {} ELSE {{"a", "x y", ""}, {"c", "c"}})

Op2(p2) == ((5 + 10) + (4 - 1))

Init == y = ([i3 \in 1..0 |-> {}] @@ 2 :> {"", "q"}) /\ x = [a |-> "c", c |-> 2] /\ z = "x y"

Next == (FALSE /\ y' = y /\ x' = x /\ z' \in Op1([a |-> 100, c |-> 3])) \/ (y' = [i4 \in 1..1 |-> {"x y", "a"}] /\ x' = x /\ z' = z)

Inv0 == (y = y) /\ ({z : v5 \in {FALSE}} \subseteq {v6 : v6 \in {"x y", "hello"}})

Inv1 == (y = y) /\ (((-1) - 100) > (4 + 1))

Bound == Cardinality(DOMAIN y) < 5 /\ Len(z) < 6

====
