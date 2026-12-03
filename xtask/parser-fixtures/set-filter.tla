---- MODULE M ----
x == {y \in S : y > 0}
z == {<<a, b>> \in S \X T : a = b}
w == {f(y) : y \in S, z \in T}
====
