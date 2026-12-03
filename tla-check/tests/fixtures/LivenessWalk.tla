---- MODULE LivenessWalk ----
EXTENDS Integers

VARIABLES x, y

Init == x = 0 /\ y = 0
Next == \/ /\ y = 0 /\ y' = 1 /\ x' = x
        \/ /\ y = 1 /\ y' = 0 /\ x' = 1 - x
Spec == Init /\ [][Next]_<<x, y>> /\ WF_<<x,y>>(Next)
Prop == <>[][x' = x]_<<x, y>>

====
