---- MODULE proof_steps_assume_prove_label ----
THEOREM T == TRUE
<1>1. ASSUME NEW x, lab :: x = x PROVE TRUE OBVIOUS
<1>2. QED BY <1>1!lab
====
