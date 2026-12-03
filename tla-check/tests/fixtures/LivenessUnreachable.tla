---- MODULE LivenessUnreachable ----
EXTENDS Naturals

VARIABLES x

Init == x = 0
Next == x' = x

Prop == ~<>(x = 1)

====
