---- MODULE expr_fairness_nonaction ----
VARIABLE x
a == WF_x(x)
b == WF_x([]TRUE)
====
