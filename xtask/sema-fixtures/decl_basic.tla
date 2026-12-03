---- MODULE decl_basic ----
EXTENDS Naturals
CONSTANTS N, M
VARIABLES x, y
Init == x = N /\ y = M
Next == x' = y
====
