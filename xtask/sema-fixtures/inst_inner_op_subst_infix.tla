---- MODULE inst_inner_op_subst_infix ----
EXTENDS Naturals
---- MODULE Hi ----
CONSTANT F(_, _)
r == F(1, 2)
====
INSTANCE Hi WITH F <- +
====
