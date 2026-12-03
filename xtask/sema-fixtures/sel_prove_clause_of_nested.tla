---- MODULE sel_prove_clause_of_nested ----
THEOREM T == ASSUME ASSUME TRUE PROVE FALSE PROVE TRUE
THEOREM U == TRUE BY T!1!2, T!1!1
====
