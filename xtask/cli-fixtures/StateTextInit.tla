---- MODULE StateTextInit ----
EXTENDS Naturals
VARIABLE x
Init == x = UNION {SUBSET(SUBSET(1..36))}
Next == x' = x
====
