---- MODULE proof_steps_define_instance ----
---- MODULE Hi ----
CONSTANT K
f == K
====
THEOREM T == TRUE
<1> DEFINE I == INSTANCE Hi WITH K <- 1
<1> QED OBVIOUS
====
