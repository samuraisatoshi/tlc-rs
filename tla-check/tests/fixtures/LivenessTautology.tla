---- MODULE LivenessTautology ----
EXTENDS Naturals

VARIABLES x

Init == x = 0
Next == x' = (x + 1) % 2

Prop == ~([](x = 0) /\ FALSE)

====
