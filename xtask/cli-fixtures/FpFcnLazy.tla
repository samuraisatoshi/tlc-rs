---- MODULE FpFcnLazy ----
EXTENDS Integers, FiniteSets
VARIABLE x
Init == x = [i \in SUBSET(1..3) |-> SUBSET(SUBSET(1..36))]
Next == x' = x
====
