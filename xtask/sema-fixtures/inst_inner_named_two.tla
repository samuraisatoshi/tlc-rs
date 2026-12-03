---- MODULE inst_inner_named_two ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
I(p) == INSTANCE Inner WITH K <- p, v <- 2
J(q) == INSTANCE Inner WITH K <- q, v <- 3
a == I(1)!op(1) + J(2)!op(2)
====
