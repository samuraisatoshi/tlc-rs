---- MODULE Structured ----
EXTENDS Integers, Sequences, FiniteSets, TLC
VARIABLES r, s, f
Init == /\ r = [a |-> 1, b |-> {1, 2}]
        /\ s = <<1, "two">>
        /\ f = [i \in 1..2 |-> i * i]
Next == /\ r' = [r EXCEPT !.a = r.a + 1]
        /\ s' = Append(s, r.a)
        /\ f' = [f EXCEPT ![1] = f[1] + 1]
Inv == r.a < 3
====
