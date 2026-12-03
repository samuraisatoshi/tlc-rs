---- MODULE FpSetPredNested ----
EXTENDS Integers, FiniteSets
VARIABLE x
Init == x = {y \in SUBSET(1..3) : y \in 1..4}
Next == x' = x
====
