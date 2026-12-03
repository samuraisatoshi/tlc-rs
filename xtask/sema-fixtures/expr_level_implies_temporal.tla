---- MODULE expr_level_implies_temporal ----
VARIABLE x
a == []x => x'
b == []x ~> x'
====
