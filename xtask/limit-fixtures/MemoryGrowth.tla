---- MODULE MemoryGrowth ----
EXTENDS Naturals
VARIABLE x
Init == x = 1
Next == \E i \in {1, 2} : x' = 2 * x + i
====
