---- MODULE inst_inner_bad_target ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
INSTANCE Inner WITH K <- 1, v <- 2, z <- 3
====
