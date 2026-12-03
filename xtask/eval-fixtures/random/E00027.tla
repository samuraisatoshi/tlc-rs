---- MODULE E00027 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES y

Op1(p1) == (CASE (3 >= 4) -> "x y" [] OTHER -> (LET v2 == <<>> IN "hello"))

Op2(p3, p4) == "x y"

Init == y = (({{3, 0}, {}, {}} \cup {{4}, {0, 2, 4}}) \cap {})

Next == (\E w5 \in {3, 1} : (([[b |-> "a"] EXCEPT !.b = "b"] = [b |-> ""]) /\ y' \in {})) \/ (y' = y) \/ (y' = {{2}, {(-1) : v6 \in {"", "q"}}, {}})

Bound == Cardinality(y) < 6

====
