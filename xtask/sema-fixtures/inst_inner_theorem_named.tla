---- MODULE inst_inner_theorem_named ----
---- MODULE Hi ----
CONSTANT K
THEOREM T == K = K
====
I == INSTANCE Hi WITH K <- 1
B == I!T
====
