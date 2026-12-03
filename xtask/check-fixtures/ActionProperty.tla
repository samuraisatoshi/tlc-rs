---- MODULE ActionProperty ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == x = 0
Next == x' = x + 1 \/ x' = x + 2
Step == [][x' = x + 1]_x
Inv == x < 10
====
