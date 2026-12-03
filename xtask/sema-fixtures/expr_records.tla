---- MODULE expr_records ----
a == [x |-> 1, y |-> 2]
b == [x : {1}, y : {2}]
c == a.x
d == [a EXCEPT !.x = 3]
e == a.z
====
