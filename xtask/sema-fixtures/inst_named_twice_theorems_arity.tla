---- MODULE inst_named_twice_theorems_arity ----
---- MODULE Hi ----
CONSTANT K
THEOREM T == K = K
====
I(x) == INSTANCE Hi WITH K <- 1
I(x, y) == INSTANCE Hi WITH K <- 2
====
