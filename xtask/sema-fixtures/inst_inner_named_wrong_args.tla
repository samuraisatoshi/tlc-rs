---- MODULE inst_inner_named_wrong_args ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
I(p) == INSTANCE Inner WITH K <- p, v <- 2
a == I(1, 2)!op(3)
b == I!op(1)
====
