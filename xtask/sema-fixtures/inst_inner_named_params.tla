---- MODULE inst_inner_named_params ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
I(p) == INSTANCE Inner WITH K <- p, v <- 2
a == I(1)!op(3)
b == I(1)!val
c == I!op(1)
====
