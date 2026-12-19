---- MODULE LiveConstLazyArg ----
EXTENDS Naturals, TLC
VARIABLE x
Two(n) == <<n, n>>
Init == x = 0
Next == x' = 1 - x
Spec == Init /\ [][Next]_x /\ WF_x(Next)
Prop == (Two(PrintT("c")) = <<TRUE, TRUE>>) => []<>(x = 1)
Same == (Two(RandomElement(1..1000)) \in {<<k, k>> : k \in 1..1000}) \/ []<>(x = 2)
====
