---- MODULE sel_step_instance_in_def ----
---- MODULE Hi ----
CONSTANT K
====
THEOREM T == TRUE
<1>i. INSTANCE Hi WITH K <- 1
<1>2. QED BY DEF <1>i
====
