---- MODULE LivenessEventuallyTrue ----
EXTENDS Naturals

VARIABLES x

Init == x = 0
Next == x' = (x + 1) % 2

Prop == []<>TRUE

====
