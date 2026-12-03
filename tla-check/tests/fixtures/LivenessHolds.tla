---- MODULE LivenessHolds ----
EXTENDS Naturals

VARIABLES x

Init == x = 0
Next == x' = (x + 1) % 3

Prop == []<>(x \in {0, 1, 2})

====
