---- MODULE inst_inner_in_let ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
a == LET I == INSTANCE Inner WITH K <- 1, v <- 2 IN I!op(3)
====
