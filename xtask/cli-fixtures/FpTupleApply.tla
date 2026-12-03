---- MODULE FpTupleApply ----
EXTENDS Integers, FiniteSets
VARIABLE x
Init == x = 0
Next == x' = (<<1, 2>>)[3]
====
