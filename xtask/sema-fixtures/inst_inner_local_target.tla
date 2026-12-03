---- MODULE inst_inner_local_target ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
INSTANCE Inner WITH K <- 1, v <- 2, hidden <- 3
====
