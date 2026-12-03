---- MODULE inst_inner_op_subst ----
---- MODULE Hi ----
CONSTANT F(_)
r == F(1)
====
g(a) == a
INSTANCE Hi WITH F <- g
====
