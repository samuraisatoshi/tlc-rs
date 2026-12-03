---- MODULE inst_inner_named ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
I == INSTANCE Inner WITH K <- 1, v <- 2
a == I!op(3)
b == I!val
c == I!hidden
====
