---- MODULE FpCupChain ----
EXTENDS Integers, FiniteSets
VARIABLE x
Init == x = (SUBSET(SUBSET(1..36))) \cup {1}
Next == x' = x
====
