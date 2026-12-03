---- MODULE expr_label_in_except ----
f == [x \in {1} |-> 1]
a == [f EXCEPT ![1] = l :: @]
====
