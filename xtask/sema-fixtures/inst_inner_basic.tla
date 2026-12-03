---- MODULE inst_inner_basic ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
VARIABLE y
INSTANCE Inner WITH K <- 1, v <- y
a == op(2)
b == val
====
