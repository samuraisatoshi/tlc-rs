---- MODULE InstanceTypeErrorBase ----
EXTENDS Naturals

CONSTANTS N, M

VARIABLES c

Node == 0 .. N - 1

vars == << c >>

Init ==
    /\ c \in [ Node -> 0 .. M - 1 ]

Next == UNCHANGED c

Spec == Init /\ [][Next]_vars

====
