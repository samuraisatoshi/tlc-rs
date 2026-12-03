---- MODULE UserFile ----
EXTENDS Naturals, TLC
VARIABLE x
Init == x = 0 /\ Print(<<"user", 1>>, TRUE) /\ PrintT("line")
Next == x' = (x + 1) % 2
====
