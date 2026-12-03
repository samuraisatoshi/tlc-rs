---- MODULE inst_inner_op_leibniz ----
---- MODULE Hi ----
CONSTANT F(_)
r == F(1)
====
g(a) == ENABLED a
INSTANCE Hi WITH F <- g
====
