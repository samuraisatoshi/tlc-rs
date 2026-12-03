---- MODULE expr_function_const ----
EXTENDS Naturals
a == [x \in {1} |-> x]
b == [x \in {1}, y \in {2} |-> x + y]
c == [<<x, y>> \in {1} \X {2} |-> x]
d == [x, y \in {1} |-> x]
====
