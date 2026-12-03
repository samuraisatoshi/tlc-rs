---- MODULE FpRecordChain ----
EXTENDS Integers, FiniteSets
VARIABLE x
Init == x = [a |-> SUBSET(SUBSET(1..36)), b |-> 1]
Next == x' = x
====
