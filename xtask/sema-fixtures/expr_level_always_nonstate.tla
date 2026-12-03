---- MODULE expr_level_always_nonstate ----
VARIABLE x
a == [](x' = 1)
b == []((x' = 1) \/ (x = 1))
====
