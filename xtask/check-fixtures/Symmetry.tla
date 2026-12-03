---- MODULE Symmetry ----
EXTENDS Integers, Sequences, FiniteSets, TLC
CONSTANT S
VARIABLES x, y
Init == x \in S /\ y \in S
Next == x' \in S /\ y' = x
Perms == Permutations(S)
Inv == x \in S
====
