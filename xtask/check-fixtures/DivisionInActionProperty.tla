---- MODULE DivisionInActionProperty ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == x = 0
Next == x' = x + 1
Step == [][x' \div (2 - x') >= 0]_x
Inv == x < 10
====
