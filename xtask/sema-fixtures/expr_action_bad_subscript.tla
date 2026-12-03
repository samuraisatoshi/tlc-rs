---- MODULE expr_action_bad_subscript ----
VARIABLE x
a == [x' = 1]_(x')
b == <<x' = 1>>_(x')
====
