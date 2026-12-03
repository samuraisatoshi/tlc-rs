---- MODULE SharedSuccessor ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == x = 0
A == x = 0 /\ x' = 1
B == x = 0 /\ x' = 1
C == x = 1 /\ x' = 0
Next == A \/ B \/ C
Inv == x < 2
====
