---- MODULE LivenessFairness ----
EXTENDS Naturals

VARIABLES x

Init == x = 0
Next == x' = IF x < 2 THEN x + 1 ELSE x

Spec == Init /\ [][Next]_x /\ WF_x(Next)

Prop == <>[](x = 2)

====
