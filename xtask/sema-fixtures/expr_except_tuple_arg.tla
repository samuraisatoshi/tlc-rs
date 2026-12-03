---- MODULE expr_except_tuple_arg ----
f == [x \in {1}, y \in {2} |-> 1]
a == [f EXCEPT ![1, 2] = 3]
====
