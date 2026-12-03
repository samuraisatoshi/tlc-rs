---- MODULE InstanceState ----
EXTENDS Naturals
VARIABLE x
I == INSTANCE InstanceStateInner WITH v <- x + 1
Init == x = 0
Next == x' = (x + 1) % 3
Spec == Init /\ [][Next]_x
InvI == I!Pos
PropI == I!Spec
====
