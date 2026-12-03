---- MODULE inst_inner_theorem ----
---- MODULE Hi ----
CONSTANT K
THEOREM T == K = K
ASSUME A == K = K
====
INSTANCE Hi WITH K <- 1
B == T
C == A
====
