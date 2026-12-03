---- MODULE expr_except_at_nested ----
EXTENDS Naturals
f == [x \in {1} |-> [y \in {1} |-> 1]]
a == [f EXCEPT ![1] = [@ EXCEPT ![1] = @ + 1]]
====
