---- MODULE expr_lambda_as_op_arg_ok ----
f(g(_)) == g(1)
b == f(LAMBDA x : x)
====
