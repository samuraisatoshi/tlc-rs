---- MODULE sel_def_instance_member_ok ----
---- MODULE Hi ----
CONSTANT K
op(a, b) == a
====
I(p) == INSTANCE Hi WITH K <- p
a == I(1)!op(2, 3)
b == I(1)!op(2, 3)!1
====
