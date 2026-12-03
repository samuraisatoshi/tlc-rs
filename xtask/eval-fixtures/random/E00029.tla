---- MODULE E00029 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES y

Op1(p1) == "a"

Init == y = Print("m1", {<<FALSE, FALSE, FALSE>>, <<FALSE, FALSE, TRUE>>})

Next == ((FALSE = (TRUE \/ TRUE)) /\ y' = y)

Inv0 == (y = y) /\ (FALSE \in (IF TRUE THEN {FALSE, TRUE} ELSE {}))

Inv1 == (y = y) /\ (<<"", "c", "a">> # (LET v2 == "" IN <<"x y", "b", "hello">>))

Bound == Cardinality(y) < 6

====
