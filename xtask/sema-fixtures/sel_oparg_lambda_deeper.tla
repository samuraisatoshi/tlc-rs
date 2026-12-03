---- MODULE sel_oparg_lambda_deeper ----
EXTENDS Naturals
h(g(_)) == g(1)
a == h(LAMBDA x : x + 1)
b == a!1!1
c == a!1!(5)
d == a!1!(5, 6)
e == a!1!@
f == a!1!<<
====
