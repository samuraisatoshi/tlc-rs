---- MODULE proof_instances_collected ----
---- MODULE Hi ----
CONSTANT K
====
THEOREM T == TRUE
<1> DEFINE I == INSTANCE Hi WITH K <- 1
<1> INSTANCE Hi WITH K <- 2
<1> QED OBVIOUS
====
