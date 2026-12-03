---- MODULE expr_except_multi_at ----
f == [x \in {1} |-> 1]
a == [f EXCEPT ![1] = @, ![1] = @]
====
