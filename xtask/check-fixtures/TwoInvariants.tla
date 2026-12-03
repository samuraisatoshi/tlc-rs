---- MODULE TwoInvariants ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == x = 0
Next == x' = x + 1
Small == x < 5
Odd == x # 2
====
