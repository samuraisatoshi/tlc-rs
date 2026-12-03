---- MODULE FpConstraint ----
EXTENDS Integers, FiniteSets
VARIABLE x
Init == x = 0
Next == x' = 1
C == (<<1, 2>>)[3] = 1
====
