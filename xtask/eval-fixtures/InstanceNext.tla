---- MODULE InstanceNext ----
EXTENDS Naturals
VARIABLE x
I == INSTANCE InstanceStateInner WITH v <- x * 2
Init == x = 1
Next == I!Next
Spec == Init /\ [][Next]_x
====
