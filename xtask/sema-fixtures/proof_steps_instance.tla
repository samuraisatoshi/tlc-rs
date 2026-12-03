---- MODULE proof_steps_instance ----
---- MODULE Hi ----
CONSTANT K
f == K
====
THEOREM T == TRUE
<1> INSTANCE Hi WITH K <- 1
<1>2. f = 1 OBVIOUS
<1> QED OBVIOUS
====
