---- MODULE LivenessSuccessorBits ----
EXTENDS Naturals

VARIABLES x

Init == x = 1
Next == x' = (x + 1) % 2

Prop == <>[](x = 1)

====
