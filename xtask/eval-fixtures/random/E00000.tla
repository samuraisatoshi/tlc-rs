---- MODULE E00000 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES y, x, z

Init == y = ((ToString("a") \o "x y") \o "a") /\ x = (IF ((3 < 2147483647) => ({1, 2} \subseteq {})) THEN (Len(<<TRUE>>) - (5 - 4)) ELSE (0 - 3)) /\ z = (((LET v1 == {} IN "") \o "x y") \o (LET v2 == [i3 \in 1..2 |-> FALSE] IN "hello"))

Next == ((CASE (x \in Int) -> ([i4 \in 1..1 |-> ""] \in {[i5 \in 1..3 |-> ""], [i6 \in 1..2 |-> "x y"]}) [] OTHER -> (x < x)) /\ y' = (IF ((IF FALSE THEN FALSE ELSE FALSE) # (x >= x)) THEN ToString("b") ELSE (IF (CASE TRUE -> FALSE [] OTHER -> FALSE) THEN "b" ELSE ToString(x))) /\ x' = x /\ z' = (CASE (IF (x >= x) THEN (x >= x) ELSE ([a |-> (-2)] # [a |-> 0])) -> ToString(ToString(TRUE)) [] OTHER -> y))

Inv0 == (y = y) /\ TRUE

Inv1 == (y = y) /\ (<<x, x, x>> \in Seq({x, x, x, x}))

Bound == Len(y) < 6 /\ (x < 1000 /\ x > -1000) /\ Len(z) < 6

vars == <<y, x, z>>

Spec == Init /\ [][Next]_vars

====
