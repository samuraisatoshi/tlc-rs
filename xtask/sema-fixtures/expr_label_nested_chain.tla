---- MODULE expr_label_nested_chain ----
EXTENDS Naturals
VARIABLE s
Inv == (l1 :: l2 :: l3 :: s < 1)
A == [](l1 :: l2 :: s' = 1)
====
