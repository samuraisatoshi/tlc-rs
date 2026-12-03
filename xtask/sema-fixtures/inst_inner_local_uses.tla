---- MODULE inst_inner_local_uses ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
INSTANCE Inner WITH K <- 1, v <- 2
a == hidden
====
