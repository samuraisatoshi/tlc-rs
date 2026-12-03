---- MODULE sel_lambda_arg ----
EXTENDS Naturals
f(g(_)) == g(1)
a == f(LAMBDA x : x + 1)
b == a!1
====
