---- MODULE expr_function_apply_tuple ----
f == [x \in {1}, y \in {2} |-> x]
a == f[1, 2]
b == f[<<1, 2>>]
c == f[1, 2, 3]
====
