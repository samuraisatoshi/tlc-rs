---- MODULE inst_inner_theorem_local ----
---- MODULE Hi ----
CONSTANT K
THEOREM T == K = K
====
LOCAL INSTANCE Hi WITH K <- 1
B == T
====
