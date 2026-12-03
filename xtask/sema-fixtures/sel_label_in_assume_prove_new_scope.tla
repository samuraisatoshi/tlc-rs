---- MODULE sel_label_in_assume_prove_new_scope ----
THEOREM T == ASSUME NEW x, ASSUME NEW y, lab :: y = x PROVE TRUE PROVE TRUE
A == T!2!lab
====
