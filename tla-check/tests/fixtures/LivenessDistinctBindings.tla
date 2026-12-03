---- MODULE LivenessDistinctBindings ----
EXTENDS Naturals

VARIABLES x

Init == x = 1
Next == x' = x

Prop == \A d \in {1, 2} : <>[](x = d)

====
