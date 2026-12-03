---- MODULE OpsTlcEval ----
EXTENDS Integers, Sequences, TLC, Bags, FiniteSets
VARIABLES x, y, t, b, g, m
Big == {i * 2 : i \in 1..5}
Init == /\ x = TLCEval(Cardinality(Big))
        /\ y = TLCEval(<<1, 2>> \o <<3>>)
        /\ t = (JavaTime > 0)
        /\ b = (SetToBag({1, 2}) \sqsubseteq SetToBag({1, 2, 3}))
        /\ g = (TLCGet("duration") >= 0)
        /\ m = DOMAIN ((1 :> "a") @@ (2 :> "b"))
Next == /\ x < 7
        /\ x' = x + 1
        /\ y' = TLCEval(Append(y, x))
        /\ UNCHANGED <<t, b, g, m>>
Bad == TLCEval(x) < 6
====
