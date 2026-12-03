---- MODULE SelfLoop ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == x = 0
Next == x' = x \/ x' = (x + 1) % 3
Inv == x < 3
====
