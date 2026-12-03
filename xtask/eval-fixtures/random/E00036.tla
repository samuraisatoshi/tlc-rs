---- MODULE E00036 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES x, y, z

Init == x = (LET v1 == 3 IN {{5, 4, 0}, {4}, {2}}) /\ y = <<>> /\ z = (LET v2 == [i3 \in 1..2 |-> TRUE] IN [a |-> "a"])

Next == (x' = {} /\ y' = y /\ z' = [z EXCEPT !.a = "a"]) \/ (x' = x /\ y' = y /\ z' = [a |-> "q"]) \/ (x' = {{}, {}, {2, 1}} /\ y' = y /\ z' = [a |-> ""])

Inv0 == (x = x) /\ (IF (<<0, 0, 1>> = <<5>>) THEN FALSE ELSE ({} \in {{"hello", "", "q"}}))

Bound == Cardinality(x) < 6 /\ Len(y) < 5

vars == <<x, y, z>>

Spec == Init /\ [][Next]_vars

====
