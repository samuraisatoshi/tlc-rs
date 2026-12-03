---- MODULE TlcGetSet ----
EXTENDS Integers, TLC
VARIABLE x
Init == x = 0 /\ TLCSet(1, 5)
Next == x' = x + 1 /\ TLCGet("level") > 0
====
