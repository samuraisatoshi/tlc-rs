---- MODULE inst_twice_unnamed_theorems ----
---- MODULE Hi ----
CONSTANT K
THEOREM T == K = K
====
INSTANCE Hi WITH K <- 1
INSTANCE Hi WITH K <- 2
====
