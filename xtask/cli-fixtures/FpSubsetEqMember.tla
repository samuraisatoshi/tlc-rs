---- MODULE FpSubsetEqMember ----
EXTENDS Integers, FiniteSets
VARIABLE x
Init == x = 0
Next == x' = IF {1, 2} \subseteq SUBSET(1..3) THEN 1 ELSE 2
====
