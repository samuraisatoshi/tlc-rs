---- MODULE FpTwoActions ----
EXTENDS Integers, FiniteSets
VARIABLE x
Init == x = 0
A == x' = 1
B == x' = (<<1, 2>>)[3]
Next == A \/ B
====
