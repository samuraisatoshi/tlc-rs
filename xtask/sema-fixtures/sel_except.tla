---- MODULE sel_except ----
f == [x \in {1} |-> 1]
a == [f EXCEPT ![1] = 2]
b == a!1
c == a!2
====
