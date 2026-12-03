---- MODULE expr_except ----
EXTENDS Naturals
f == [x \in {1} |-> 1]
a == [f EXCEPT ![1] = 2]
b == [f EXCEPT ![1] = @ + 1]
c == [f EXCEPT ![1] = 2, ![2] = 3]
d == [f EXCEPT ![1][2] = 3]
====
