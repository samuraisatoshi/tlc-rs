---- MODULE SymmetryTrace ----
EXTENDS Integers, Sequences, FiniteSets, TLC
CONSTANT S
VARIABLES x, n
Init == x \in S /\ n = 0
Next == n < 3 /\ n' = n + 1 /\ x' \in S
Perms == Permutations(S)
Inv == n < 3
====
