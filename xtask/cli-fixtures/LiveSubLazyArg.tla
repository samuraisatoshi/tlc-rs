---- MODULE LiveSubLazyArg ----
EXTENDS Naturals, TLC
VARIABLE x
Two(n) == <<n, n>>
Init == x = 0
Next == x' = 1 - x
Spec == Init /\ [][Next]_x /\ WF_x(Next)
Diag == {<<k, k>> : k \in 1..1000}
Prop == []<><<Next>>_(Two(RandomElement(1..1000)) \in Diag)
====
