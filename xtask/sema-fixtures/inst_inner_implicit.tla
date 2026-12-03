---- MODULE inst_inner_implicit ----
CONSTANT K
VARIABLE v
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
INSTANCE Inner
a == op(2)
====
