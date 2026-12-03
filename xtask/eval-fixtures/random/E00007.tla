---- MODULE E00007 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES y, z

Op1(p1) == (<<0, 1>> \o (CASE TRUE -> <<>> [] OTHER -> <<3, 3>>))

Init == y = (IF TRUE THEN {} ELSE {{"x y"}, {"q", "b"}}) /\ z = <<{1, 4}, {4}, {}>>

Next == (y' = y /\ z' = <<{4, 2, 5}>>) \/ (y' = {{"a"}, {"x y"}, {"b", "hello", "hello"}, {"b", "x y", "x y"}} /\ z' = Tail(Append(z, {}))) \/ (y' = (IF TRUE THEN y ELSE y) /\ z' = Tail(Append(z, {2})))

Bound == Cardinality(y) < 6 /\ Len(z) < 5

vars == <<y, z>>

Spec == Init /\ [][Next]_vars

====
