---- MODULE expr_temporal ----
VARIABLE x
a == []TRUE
b == <>TRUE
c == []<>(x = 1)
d == <>[](x = 1)
e == (x = 1) ~> (x = 2)
f == []x
g == (x = 1) -+-> (x = 2)
h == (x = 1) \cdot (x' = 2)
====
