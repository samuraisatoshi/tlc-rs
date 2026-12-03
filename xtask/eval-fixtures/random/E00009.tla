---- MODULE E00009 ----
EXTENDS Integers, Sequences, FiniteSets, TLC

VARIABLES z

Op1(p1, p2) == Cardinality({4, 1, 2147483647, 4})

Init == z = (<<"hello", "hello">> # <<"", "a", "c">>)

Next == (z' = z) \/ (((-4) \in DOMAIN [i3 \in 1..1 |-> 0]) /\ z' = z)

Inv0 == (z = z) /\ ((4 - 0) < (CASE z -> 0 [] OTHER -> 3))

Inv1 == (z = z) /\ z

Inv2 == (ENABLED Next) \/ TRUE

Bound == TRUE

====
