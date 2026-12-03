---- MODULE BagsClosure ----
EXTENDS Naturals, Bags
VARIABLE b
Init == b = SetToBag({1, 2})
Next == b' = b (+) SetToBag({2, 3})
Inv == /\ BagCardinality(b) >= 2
       /\ BagIn(2, b)
       /\ CopiesIn(2, b) >= 1
       /\ BagToSet(b) = {1, 2, 3} \/ BagToSet(b) = {1, 2}
Cap == BagCardinality(b) < 10
====
