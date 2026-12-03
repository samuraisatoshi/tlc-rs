---- MODULE E00016 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES y

Op1(p1, p2) == (LET v3 == [a |-> p2, b |-> "x y", c |-> "c"] IN (CASE FALSE -> [i4 \in 1..2 |-> FALSE] [] OTHER -> [i5 \in 1..3 |-> TRUE]))

Op2(p6) == ((0 + 3) * (2 * 5))

Init == y = <<>>

Next == (((CASE FALSE -> {1, 3, 3} [] OTHER -> {1, 5}) \subseteq (IF TRUE THEN {3, 4, 5} ELSE {3, 2})) /\ y' = y)

Inv0 == (y = y) /\ ([[a |-> "c", c |-> "x y"] EXCEPT !.c = "hello"] = (IF TRUE THEN [a |-> "a", c |-> "x y"] ELSE [a |-> "b", c |-> "c"]))

Bound == Len(y) < 5

====
