---- MODULE inst_inner_in_let_param ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
a(p) == LET I == INSTANCE Inner WITH K <- p, v <- 2 IN I!op(3)
====
