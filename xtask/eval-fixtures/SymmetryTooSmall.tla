---- MODULE SymmetryTooSmall ----
EXTENDS Naturals, TLC
CONSTANTS A, B
VARIABLE x
Init == x \in {A, B}
Next == x' = IF x = A THEN B ELSE A
Sym == Permutations({A}) \cup Permutations(B)
====
