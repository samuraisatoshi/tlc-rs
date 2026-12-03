---- MODULE proof_steps_nested ----
THEOREM T == TRUE
<1>1. TRUE
  <2>1. TRUE OBVIOUS
  <2>2. QED BY <2>1
<1>2. QED BY <1>1
====
