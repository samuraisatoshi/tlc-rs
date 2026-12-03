---- MODULE expr_action_forms ----
VARIABLE x
a == [x' = 1]_x
b == <<x' = 1>>_x
c == [x' = 1]_<<x, x>>
d == <<x' = 1>>_<<x>>
e == [TRUE]_x
f == <<TRUE>>_1
====
