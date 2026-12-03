---- MODULE sel_let_name_args ----
a == LET b(x) == x IN b(1)
c == a!b(2)
d == a!b
====
