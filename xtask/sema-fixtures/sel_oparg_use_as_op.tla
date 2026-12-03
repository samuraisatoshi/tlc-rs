---- MODULE sel_oparg_use_as_op ----
h(g(_)) == g(1)
k(m(_)) == m(2)
a == h(LAMBDA x : x)
b == k(a!1)
====
