---- MODULE FpView ----
EXTENDS Integers, FiniteSets
VARIABLE x
Init == x = 0
Next == x' = 1
V == (<<1, 2>>)[3]
====
