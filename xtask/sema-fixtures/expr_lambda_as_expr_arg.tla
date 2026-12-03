---- MODULE expr_lambda_as_expr_arg ----
f(a) == a
b == f(LAMBDA x : x)
====
