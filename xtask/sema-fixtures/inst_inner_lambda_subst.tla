---- MODULE inst_inner_lambda_subst ----
---- MODULE Hi ----
CONSTANT F(_)
r == F(1)
====
INSTANCE Hi WITH F <- LAMBDA a : a
====
