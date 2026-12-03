---- MODULE Sets ----
\* Teste de carga de conjuntos e sequências: um subconjunto de 1..N que ganha e perde elementos e
\* uma fila de até quatro elementos, com União, Diferença, Cardinality, Append e Tail.
EXTENDS Integers, FiniteSets, Sequences
CONSTANT N
VARIABLES s, q
Init == s = {} /\ q = <<>>
Next == \/ \E i \in 1..N : i \notin s /\ s' = s \cup {i} /\ UNCHANGED q
        \/ \E i \in s : s' = s \ {i} /\ UNCHANGED q
        \/ Len(q) < 4 /\ \E i \in 1..2 : q' = Append(q, i) /\ UNCHANGED s
        \/ q # <<>> /\ q' = Tail(q) /\ UNCHANGED s
Inv == Cardinality(s) <= N /\ Len(q) <= 4
====
