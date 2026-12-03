---- MODULE E00006 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES z, x

Init == z = "x y" /\ x = (IF (Print("m2", 2) < 100) THEN <<>> ELSE <<UNION {{0, 5}, {}}>>)

Next == ((\A v1 \in {v2 : v2 \in {"x y", "a", "a"}} : FALSE) /\ z' = ("" \o (IF (z \in {"b", "b"}) THEN "" ELSE (z \o z))) /\ x' = <<{4, 100}, {2, 2, 1}>>) \/ (UNCHANGED z /\ x' \in UNION {v3 \in {{}} : (FALSE \/ TRUE)})

Inv0 == (z = z) /\ ((TRUE \in BOOLEAN) /\ (CASE FALSE -> FALSE [] OTHER -> FALSE))

Inv1 == (z = z) /\ ((5 - 0) > (10 * 3))

Bound == Len(z) < 6 /\ Len(x) < 5

====
