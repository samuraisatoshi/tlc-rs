---- MODULE E00012 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES y, z

Init == y = [i1 \in 1..2 |-> FALSE] /\ z = [a |-> (LET v2 == (1 > 100) IN "a"), b |-> {("hello" \in {"", "", "b"}), ([i3 \in 1..0 |-> 3] \in {[i4 \in 1..0 |-> 2], [i5 \in 1..3 |-> 4]})}, c |-> {Print("m2", "a"), "a", (IF FALSE THEN "hello" ELSE "q"), (IF TRUE THEN "q" ELSE "hello")}]

Next == (({FALSE, TRUE, TRUE, FALSE} # UNION {{}, {FALSE, FALSE, TRUE}}) /\ y' \in {[i6 \in 1..0 |-> (<<3>> \in {<<>>})], y, [i7 \in 1..1 |-> (i7 > i7)]} /\ z' = z) \/ (((CASE FALSE -> TRUE [] OTHER -> TRUE) => (1 > 10)) /\ UNCHANGED y /\ z' = z) \/ (((~FALSE) <=> (TRUE \in BOOLEAN)) /\ y' = y /\ z' = z)

Inv0 == (y = y) /\ ((0 > 0) => (2 <= 5))

Bound == Cardinality(DOMAIN y) < 5

====
