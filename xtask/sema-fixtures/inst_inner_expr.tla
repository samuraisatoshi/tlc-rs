---- MODULE inst_inner_expr ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
VARIABLE y
INSTANCE Inner WITH K <- y + 1, v <- y'
====
