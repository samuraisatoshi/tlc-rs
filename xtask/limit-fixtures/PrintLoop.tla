---- MODULE PrintLoop ----
EXTENDS Naturals, TLC
CONSTANT Lines
VARIABLE x
Init == x = 0
Next == /\ PrintT("the quick brown fox jumps over the lazy dog, again and again")
        /\ x' = (x + 1) % Lines
====
