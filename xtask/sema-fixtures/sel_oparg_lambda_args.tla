---- MODULE sel_oparg_lambda_args ----
EXTENDS Naturals
h(g(_, _)) == g(1, 2)
a == h(LAMBDA x, y : x + y)
b == a!1!(5, 6)
c == a!1!(5)
d == a!1!@(5)
====
