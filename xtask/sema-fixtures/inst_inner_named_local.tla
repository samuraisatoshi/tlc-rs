---- MODULE inst_inner_named_local ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
LOCAL I == INSTANCE Inner WITH K <- 1, v <- 2
a == I!op(1)
====
