---- MODULE FpConstUnmarked ----
EXTENDS Integers, FiniteSets
VARIABLE x
S == SUBSET(SUBSET(1..36))
Init == x = S
Next == x' = x
====
