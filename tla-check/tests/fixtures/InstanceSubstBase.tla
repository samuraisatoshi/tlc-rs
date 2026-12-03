---- MODULE InstanceSubstBase ----
EXTENDS Naturals

VARIABLES v, x

vars == <<v, x>>

Init == v = 0 /\ x = 0
Next == v' = v /\ x' = x

Spec == Init /\ [][Next]_vars /\ WF_vars(Next)

====
