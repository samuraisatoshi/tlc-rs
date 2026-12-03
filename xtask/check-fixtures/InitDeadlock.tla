---- MODULE InitDeadlock ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == x = 0
Next == FALSE
Inv == x = 0
====
