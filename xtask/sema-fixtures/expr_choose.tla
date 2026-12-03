---- MODULE expr_choose ----
a == CHOOSE x : x = 1
b == CHOOSE x \in {1} : x = 1
c == CHOOSE <<x, y>> \in {1} \X {2} : x = y
d == CHOOSE <<x, y>> : TRUE
====
