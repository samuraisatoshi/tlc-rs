---- MODULE proof_steps_duplicate_nested ----
THEOREM T == TRUE
<1>1. TRUE
  <2>1. TRUE OBVIOUS
  <2>2. QED OBVIOUS
<1>2. TRUE
  <2>1. TRUE OBVIOUS
  <2>2. QED OBVIOUS
<1>3. QED OBVIOUS
====
