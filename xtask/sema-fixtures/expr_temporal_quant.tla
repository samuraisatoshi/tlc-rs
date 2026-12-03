---- MODULE expr_temporal_quant ----
VARIABLE x
a == \EE y : []TRUE
b == \AA y : <>TRUE
c == \EE y : y' = 1
d == \EE y \in {1} : TRUE
====
