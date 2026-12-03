---- MODULE inst_inner_op_subst_arity ----
---- MODULE Hi ----
CONSTANT F(_)
r == F(1)
====
g(a, b) == a
INSTANCE Hi WITH F <- g
====
