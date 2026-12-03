---- MODULE step_expr_instance_name ----
---- MODULE Hi ----
CONSTANT K
====
I == INSTANCE Hi WITH K <- 1
THEOREM T == TRUE
<1>1. I OBVIOUS
<1>2. QED OBVIOUS
====
