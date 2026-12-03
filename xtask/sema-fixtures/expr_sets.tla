---- MODULE expr_sets ----
EXTENDS Naturals
a == {1, 2, 3}
b == {}
c == {{}}
d == {x \in {1} : x = 1}
e == {x + 1 : x \in {1, 2}}
f == {<<x, y>> \in {1} \X {2} : x = y}
====
