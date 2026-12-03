---- MODULE TlcGetCounts ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == /\ x = 0
        /\ TLCGet("level") = 0
        /\ TLCGet("diameter") = 1
        /\ TLCGet("distinct") = 0
        /\ TLCGet("queue") = 0
Next == /\ x' = x + 1
        /\ TLCGet("level") = x + 1
        /\ TLCGet("distinct") = x + 1
        /\ TLCGet("diameter") = x + 1
        /\ TLCGet("queue") = 0
        /\ TLCSet("exit", x = 5)
Inv == TRUE
====
