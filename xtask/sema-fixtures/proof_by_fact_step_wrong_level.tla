---- MODULE proof_by_fact_step_wrong_level ----
THEOREM T == TRUE
<1>1. TRUE
  <2>1. TRUE OBVIOUS
  <2>2. QED BY <1>1
<1>2. QED BY <1>1
====
