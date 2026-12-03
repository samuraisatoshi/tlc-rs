---- MODULE SymmetryFcn ----
EXTENDS Naturals, FiniteSets, TLC
CONSTANTS P
VARIABLES owner, pending
Init == owner = [p \in P |-> 0] /\ pending = {}
Next == \E p \in P : /\ owner[p] < 2
                      /\ owner' = [owner EXCEPT ![p] = @ + 1]
                      /\ pending' = pending \cup {p}
Sym == Permutations(P)
Inv == Cardinality(pending) <= 3
====
