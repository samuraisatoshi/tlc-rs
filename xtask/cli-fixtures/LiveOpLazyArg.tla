---- MODULE LiveOpLazyArg ----
EXTENDS Naturals, TLC
VARIABLE x
Two(n) == <<n, n>>
Init == x = 0
Next == x' = 1 - x
Spec == Init /\ [][Next]_x /\ WF_x(Next)
Ev(k) == []<>(x = 1 /\ k = <<TRUE, TRUE>>)
EvSame(k) == []<>(x = 1 /\ k[1] = k[2])
Prop == Ev(Two(PrintT("b")))
Same == EvSame(Two(RandomElement(1..1000000)))
====
