---- MODULE inst_named_twice_theorems ----
---- MODULE Hi ----
CONSTANT K
THEOREM T == K = K
ASSUME A == K = K
====
I(x) == INSTANCE Hi WITH K <- 1
I(x) == INSTANCE Hi WITH K <- 2
====
