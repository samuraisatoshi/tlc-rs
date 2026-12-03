---- MODULE StateTextNext ----
EXTENDS Integers
VARIABLES x, y
Init == x = 0 /\ y = 0
Next == /\ y' = UNION {SUBSET(SUBSET(1..36))}
        /\ x' = 1 \div 0
====
