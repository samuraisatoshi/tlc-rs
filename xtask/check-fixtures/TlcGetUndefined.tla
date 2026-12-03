---- MODULE TlcGetUndefined ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == x = 0
Next == x' = TLCGet(7)
Inv == TRUE
====
