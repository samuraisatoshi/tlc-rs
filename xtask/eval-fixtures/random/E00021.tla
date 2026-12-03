---- MODULE E00021 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES y, z, x

Init == y = [c |-> [[c |-> 5] EXCEPT !.c = (CHOOSE v1 \in {(-2), 1, 2} : TRUE)]] /\ z = (IF (SubSeq(<<FALSE, TRUE>>, 3, 0) \in {<<FALSE, TRUE, TRUE>>, <<TRUE, TRUE>>, <<FALSE, TRUE>>, <<FALSE, TRUE, FALSE>>}) THEN "x y" ELSE "x y") /\ x = Cardinality(({TRUE : v2 \in {0}} \cap {v3 \in {TRUE} : v3}))

Next == (y' = [c |-> [c |-> (x % x)]] /\ z' = z /\ x' = x) \/ (\E w4 \in {4, 2, 3} : (y' = [c |-> (CASE (TRUE /\ FALSE) -> [[c |-> 1] EXCEPT !.c = w4] [] OTHER -> [c |-> 2147483647])] /\ z' = z /\ x' = w4)) \/ (Print("m3", (LET v6 == [i7 \in 1..3 |-> TRUE] IN FALSE)) /\ y' = [c |-> [c |-> 2]] /\ z' \in {"b", "x y"} /\ x' = (LET v5 == ("x y" \o (IF TRUE THEN z ELSE z)) IN ((x + x) * (x * x))))

Inv0 == (y = y) /\ Print("m0", (x # x))

Inv1 == (y = y) /\ (\A v8 \in ({2147483647, 3} \ {1, 4}) : (v8 > x))

Inv2 == (ENABLED Next) \/ TRUE

Bound == Len(z) < 6 /\ (x < 1000 /\ x > -1000)

====
