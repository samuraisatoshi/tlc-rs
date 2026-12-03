---- MODULE expr_temporal_in_set ----
VARIABLE x
a == {x : y \in []TRUE}
b == \E y \in []TRUE : TRUE
c == [y \in []TRUE |-> 1]
====
