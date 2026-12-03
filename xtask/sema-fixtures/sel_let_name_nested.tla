---- MODULE sel_let_name_nested ----
a == LET b == LET c == 1 IN c IN b
d == a!b!c
====
