---- MODULE proof_steps_assume_prove_label_scope ----
THEOREM T == ASSUME NEW x, lab :: x = x PROVE TRUE
<1>1. QED BY T!lab
====
