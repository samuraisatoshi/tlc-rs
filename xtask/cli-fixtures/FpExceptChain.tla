---- MODULE FpExceptChain ----
EXTENDS Integers, FiniteSets
VARIABLE x
Init == x = [i \in 1..2 |-> 0]
Next == x' = [x EXCEPT ![1] = SUBSET(SUBSET(1..36))]
====
