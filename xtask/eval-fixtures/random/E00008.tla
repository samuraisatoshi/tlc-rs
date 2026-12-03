---- MODULE E00008 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES x, z

Op1(p1, p2) == ((IF TRUE THEN [i3 \in 1..0 |-> "hello"] ELSE [i4 \in 1..3 |-> "c"]) @@ (2 + 4) :> ("a" \o "q"))

Op2(p5, p6) == (IF (4 < 4) THEN <<>> ELSE (CASE TRUE -> <<"c">> [] OTHER -> <<"a">>))

Init == x = (CASE (\A v7 \in UNION {{"b", "c"}, {"hello"}} : (IF TRUE THEN FALSE ELSE TRUE)) -> {Len(<<0, 2, 0>>), 1, Print("m0", 0)} [] OTHER -> (4..4)) /\ z = {v8 \in {[i10 \in 1..1 |-> i10] : v9 \in {}} : (CASE (2147483647 >= 0) -> (5 \in Nat) [] OTHER -> (<<1>> = <<>>))}

Next == (\E w11 \in {2} : (x' = {1, w11, Len((<<FALSE, FALSE>> \o <<TRUE, FALSE, TRUE>>)), w11} /\ z' = [{} -> {}]))

Inv0 == (x = x) /\ ("hello" \in (LET v12 == {TRUE, TRUE, TRUE} IN {"c"}))

Inv1 == (x = x) /\ ((IF TRUE THEN TRUE ELSE TRUE) \/ (IF TRUE THEN FALSE ELSE FALSE))

Bound == Cardinality(x) < 6 /\ Cardinality(z) < 6

vars == <<x, z>>

Spec == Init /\ [][Next]_vars

====
