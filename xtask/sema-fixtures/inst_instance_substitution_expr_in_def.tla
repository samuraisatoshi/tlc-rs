---- MODULE inst_instance_substitution_expr_in_def ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
VARIABLE y
I(a) == INSTANCE Inner WITH K <- a, v <- y
b == I(1)!op(1) + I(2)!val
====
