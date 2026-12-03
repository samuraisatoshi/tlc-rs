---- MODULE expr_fairness ----
VARIABLE x
A == x' = 1
a == WF_x(A)
b == SF_x(A)
c == WF_<<x, x>>(A)
d == SF_<<x>>(A)
e == WF_x(TRUE)
f == WF_(x')(A)
====
