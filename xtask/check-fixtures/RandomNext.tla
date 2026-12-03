---- MODULE RandomNext ----
EXTENDS Integers, TLC, Randomization
VARIABLES x, n
Init == x = 0 /\ n = 0
Next == n < 4 /\ n' = n + 1 /\ x' \in {RandomElement(1..20), RandomElement(1..20)}
Inv == n < 3
====
