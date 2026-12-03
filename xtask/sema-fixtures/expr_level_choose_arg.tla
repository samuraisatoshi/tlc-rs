---- MODULE expr_level_choose_arg ----
VARIABLE x
a == CHOOSE y : y = x'
b == CHOOSE y \in {x'} : TRUE
====
