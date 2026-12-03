---- MODULE expr_temporal_action ----
VARIABLE x
a == [](x' = 1)
b == <>(x' = 1)
c == (x' = 1) ~> (x = 2)
d == [][x' = 1]_x
e == []<<x' = 1>>_x
====
