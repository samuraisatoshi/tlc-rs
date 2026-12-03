---- MODULE inst_inner_named_decl_clash ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
I == INSTANCE Inner WITH K <- 1, v <- 2
I == 3
====
