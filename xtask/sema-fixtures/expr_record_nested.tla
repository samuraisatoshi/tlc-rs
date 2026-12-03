---- MODULE expr_record_nested ----
a == [x |-> [y |-> 1]]
b == a.x.y
c == [a EXCEPT !.x.y = 2]
====
