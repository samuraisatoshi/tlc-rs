---- MODULE expr_level_record_arg ----
VARIABLE x
a == [r |-> x']
b == [r : {x'}]
c == [x'].r
====
