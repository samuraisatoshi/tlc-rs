---- MODULE E00033 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES z, y

Init == z = SelectSeq(SubSeq(<<3>>, (0 + 5), (CHOOSE v2 \in {1, 3} : TRUE)), LAMBDA q1: (LET v3 == "" IN (FALSE => TRUE))) /\ y = [i4 \in 1..1 |-> {v5 \in {} : (i4 >= i4)}]

Next == (\E w6 \in {4, 5, 2} : (z' \in ({v7 \in {<<2>>, <<2>>, <<>>} : ({"a", "q", "x y"} \subseteq {"c", ""})} \cap UNION {{<<4>>}, {<<5, 0, 1>>, <<2, 3>>}, {<<5, 4>>}, {<<1, 3>>, <<4, 1>>, <<(-1)>>}}) /\ y' = [[i8 \in 1..3 |-> (CASE FALSE -> {"b", "c"} [] OTHER -> {""})] EXCEPT ![Cardinality({w6})] = {}])) \/ ((\E v10 \in {v11 : v11 \in {3, 4, 1}} : (TRUE \/ FALSE)) /\ z' = Append(<<0, 4, 3>>, (-(2 + 1))) /\ y' = [i9 \in 1..2 |-> {("" \o "")}]) \/ (z' = Print("m3", (IF (FALSE \/ TRUE) THEN z ELSE <<5, 2, 4>>)) /\ y' = [i12 \in 1..3 |-> {"hello", ToString(i12), (LET v13 == "q" IN v13)}])

Inv0 == (z = z) /\ ((~FALSE) <=> Print("m0", FALSE))

Inv1 == (z = z) /\ Print("m2", ("x y" \in {}))

Bound == Len(z) < 5 /\ Cardinality(DOMAIN y) < 5

====
