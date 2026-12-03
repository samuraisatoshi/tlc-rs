---- MODULE inst_inner_target_duplicate ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
INSTANCE Inner WITH K <- 1, K <- 2, v <- 3
====
