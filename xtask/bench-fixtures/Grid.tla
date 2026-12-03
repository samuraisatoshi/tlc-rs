---- MODULE Grid ----
\* Teste de carga de contadores inteiros: três contadores de 0 a N, uma ação por contador.
EXTENDS Integers
CONSTANT N
VARIABLES x, y, z
Init == x = 0 /\ y = 0 /\ z = 0
Next == \/ x < N /\ x' = x + 1 /\ UNCHANGED <<y, z>>
        \/ y < N /\ y' = y + 1 /\ UNCHANGED <<x, z>>
        \/ z < N /\ z' = z + 1 /\ UNCHANGED <<x, y>>
TypeOK == x \in 0..N /\ y \in 0..N /\ z \in 0..N
====
