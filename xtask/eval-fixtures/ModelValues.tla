---- MODULE ModelValues ----
EXTENDS Naturals, TLC
CONSTANTS A, B, Set
VARIABLES x, y
Init == x = A /\ y = [e \in Set |-> B]
Next == /\ x' \in Set
        /\ y' = [y EXCEPT ![x] = x']
Inv == x \in Set
====
