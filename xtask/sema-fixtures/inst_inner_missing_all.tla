---- MODULE inst_inner_missing_all ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
INSTANCE Inner
====
