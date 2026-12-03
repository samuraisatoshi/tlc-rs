---- MODULE E00031 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES y, x, z

Init == y = Len(<<0, 4>>) /\ x = (CASE (2 <= 0) -> ({{"a", "a", "x y"}, {"hello", "a", "x y"}} \ {{}}) [] OTHER -> {{} : v1 \in {}}) /\ z = {TRUE, TRUE, TRUE}

Next == ((~(~FALSE)) /\ y' = y /\ x' = x /\ z' = (IF (y \in Nat) THEN (CASE TRUE -> z [] OTHER -> z) ELSE {FALSE}))

Inv0 == (y = y) /\ FALSE

Bound == (y < 1000 /\ y > -1000) /\ Cardinality(x) < 6 /\ Cardinality(z) < 6

====
