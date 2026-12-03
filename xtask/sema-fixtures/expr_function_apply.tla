---- MODULE expr_function_apply ----
f == [x \in {1} |-> x]
a == f[1]
b == f[1][1]
c == [x \in {1} |-> f][1][1]
d == DOMAIN f
====
