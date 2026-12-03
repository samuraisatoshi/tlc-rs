---- MODULE WorkersQueue ----
EXTENDS Naturals
VARIABLE s

\* Cinco estados iniciais distintos; so o primeiro tem sucessor. Espelha o AssignmentInit do
\* corpus do jar, onde a fila fica com 3 estados quando o unico worker acha o deadlock.
Init == \/ s = 0
        \/ s = 1
        \/ s = 2
        \/ s = 3
        \/ s = 4

Next == /\ s = 0
        /\ s' = 0

====
