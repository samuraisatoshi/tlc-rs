---- MODULE inst_inner_named_param_clash ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
I(K) == INSTANCE Inner WITH K <- K, v <- 2
====
