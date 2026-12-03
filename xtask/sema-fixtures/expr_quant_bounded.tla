---- MODULE expr_quant_bounded ----
a == \E x \in {1} : x = 1
b == \A x \in {1}, y \in {2} : x = y
c == \E x, y \in {1} : x = y
d == \E <<x, y>> \in {1} \X {2} : x = y
====
