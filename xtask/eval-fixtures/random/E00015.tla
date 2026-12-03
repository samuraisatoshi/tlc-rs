---- MODULE E00015 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES x, y, z

Op1(p1, p2) == {v3 \in Print("m2", p1) : (\A v4 \in p1 : FALSE)}

Init == x = (0 + 2) /\ y = (4 >= 2) /\ z = <<TRUE, FALSE, TRUE>>

Next == (((y = y) <=> (IF y THEN y ELSE y)) /\ x' = (x + x) /\ UNCHANGED y /\ z' = <<FALSE, TRUE>>) \/ (y /\ x' = (IF y THEN x ELSE x) /\ y' = (x <= x) /\ z' = <<>>)

Inv0 == (x = x) /\ (Cardinality({5, 10}) < Cardinality({TRUE, TRUE}))

Inv1 == (x = x) /\ (FALSE => y)

Bound == (x < 1000 /\ x > -1000) /\ Len(z) < 5

vars == <<x, y, z>>

Spec == Init /\ [][Next]_vars

====
