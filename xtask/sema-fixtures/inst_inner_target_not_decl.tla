---- MODULE inst_inner_target_not_decl ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
INSTANCE Inner WITH K <- 1, v <- 2, op <- 3
====
