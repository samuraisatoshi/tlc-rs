---- MODULE E00002 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES z

Init == z = [a |-> [a |-> 2147483647, b |-> 2], b |-> {2}, c |-> [[a |-> "a", b |-> "q"] EXCEPT !.b = "q"]]

Next == (z' = [[z EXCEPT !.a = [a |-> 5, b |-> 3]] EXCEPT !.a = [a |-> 0, b |-> 3]]) \/ (((1 < 4) \/ ({} \subseteq {"q"})) /\ z' = z)

Inv0 == (z = z) /\ (([i1 \in 1..2 |-> FALSE] = [i2 \in 1..2 |-> TRUE]) => (FALSE = FALSE))

Inv1 == (z = z) /\ TRUE

Bound == TRUE

====
