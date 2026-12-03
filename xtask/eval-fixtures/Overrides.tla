---- MODULE Overrides ----
EXTENDS Naturals, FiniteSets
CONSTANTS K, Names, Limit
VARIABLE n
Init == n = 0
Next == n' = IF n < Limit THEN n + K ELSE n
Cap == 7
Cap2 == 3
Inv == n <= Cap
Con == n < Cap
====
