---- MODULE inst_inner_op_subst_lambda_arity ----
---- MODULE Hi ----
CONSTANT F(_)
r == F(1)
====
INSTANCE Hi WITH F <- LAMBDA a, b : a
====
