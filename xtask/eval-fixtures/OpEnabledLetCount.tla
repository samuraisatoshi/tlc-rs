---- MODULE OpEnabledLetCount ----
EXTENDS Naturals, TLC
VARIABLE x
ASSUME TLCSet(1, 0)
Dbl(n) == n + n
Bump == TLCSet(1, TLCGet(1) + 1)
Init == x = 0
Next == x' = x
Inv == LET a == IF Bump THEN x + 1 ELSE 0
       IN /\ a = 1
          /\ ENABLED (x' = Dbl(a) - 2)
          /\ TLCGet(1) < 3
====
