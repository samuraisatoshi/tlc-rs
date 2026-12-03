---- MODULE InstanceStateInner ----
EXTENDS Naturals
VARIABLE v
Init == v = 0
Next == v' = (v + 1) % 4
Pos == v >= 1
Spec == Init /\ [][Next]_v
====
