---- MODULE expr_case_nested ----
a == CASE TRUE -> CASE FALSE -> 1 [] OTHER -> 2 [] OTHER -> 3
====
