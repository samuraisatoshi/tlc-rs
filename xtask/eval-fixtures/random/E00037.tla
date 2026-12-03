---- MODULE E00037 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES y, x

Init == y = <<>> /\ x = (((3 + 5) * Len(<<>>)) + Print("m1", (2 + 4)))

Next == ((IF (x > x) THEN ({} \subseteq {"b"}) ELSE (x < x)) /\ y' = <<5, 1, (-2)>> /\ x' = x) \/ (y' \in (LET v1 == [a |-> (x + x), b |-> (CASE FALSE -> "" [] OTHER -> "hello"), c |-> 0] IN {}) /\ x' = (((x * x) * (x + x)) * Cardinality({v2 \in {TRUE, FALSE} : v2}))) \/ (y' = (IF ({FALSE, FALSE} \subseteq (IF FALSE THEN {TRUE, TRUE, TRUE} ELSE {TRUE})) THEN Append(Append(y, x), x) ELSE y) /\ x' = x)

Inv0 == (y = y) /\ (Len(<<"q", "q">>) \in (CASE FALSE -> {5, 3} [] OTHER -> {1}))

Inv1 == (ENABLED Next) \/ TRUE

Bound == Len(y) < 5 /\ (x < 1000 /\ x > -1000)

====
