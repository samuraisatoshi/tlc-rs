---- MODULE sel_instance_member_in_def_args ----
---- MODULE Hi ----
CONSTANT K
a \prec b == a
op(a, b) == a
====
I(p) == INSTANCE Hi WITH K <- p
THEOREM T == TRUE BY DEF I(1)!op
====
