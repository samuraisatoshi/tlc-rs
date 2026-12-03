---- MODULE LivenessInstanceSubst ----
EXTENDS Naturals, Sequences

VARIABLES v, w

doubles == <<v, w>>

RECURSIVE sumList(_)
sumList(s) == IF s = <<>> THEN 0 ELSE Head(s) + sumList(Tail(s))

I == INSTANCE InstanceSubstBase WITH v <- sumList(doubles), x <- w

Init == v = 0 /\ w = 0
Next == v' = v /\ w' = w
Spec == Init /\ [][Next]_<<v, w>>

Refines == I!Spec

====
