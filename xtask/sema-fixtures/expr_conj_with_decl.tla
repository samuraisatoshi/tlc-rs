---- MODULE expr_conj_with_decl ----
VARIABLE x
a == /\ x = 1
     /\ x' = 2
     /\ UNCHANGED x
====
