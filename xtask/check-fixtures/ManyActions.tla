---- MODULE ManyActions ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLES x, y
Init == x = 0 /\ y = 0
IncX == x < 3 /\ x' = x + 1 /\ y' = y
IncY == y < 3 /\ y' = y + 1 /\ x' = x
Reset == x = 3 /\ y = 3 /\ x' = 0 /\ y' = 0
Next == IncX \/ IncY \/ Reset
Inv == x + y < 6
====
