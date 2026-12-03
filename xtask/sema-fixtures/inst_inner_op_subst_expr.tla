---- MODULE inst_inner_op_subst_expr ----
---- MODULE Hi ----
CONSTANT F(_)
r == F(1)
====
INSTANCE Hi WITH F <- 3
====
