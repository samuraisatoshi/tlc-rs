---- MODULE ActionConstraint ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLE x
Init == x = 0
Next == x' = x + 1 \/ x' = x + 2
Bound == x < 6
NoThree == x' # 3
Inv == x <= 10
====
