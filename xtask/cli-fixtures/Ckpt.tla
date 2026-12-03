---- MODULE Ckpt ----
EXTENDS Naturals
VARIABLES x, y
Init == x = 0 /\ y = 0
Next == \/ x' = 1 /\ y' = y
        \/ y' = 1 /\ x' = x
Inv == x + y < 2
====
