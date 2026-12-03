---- MODULE TlcSetLocals ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLES x, y
Init == /\ TLCSet(1, 10)
        /\ x = 0
        /\ y = TLCGet(1)
Next == /\ x < 3
        /\ TLCSet(2, TLCGet(1) + x)
        /\ x' = x + 1
        /\ y' = TLCGet(2)
Inv == TRUE
====
