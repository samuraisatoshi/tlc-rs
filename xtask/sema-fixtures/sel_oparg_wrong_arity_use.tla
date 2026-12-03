---- MODULE sel_oparg_wrong_arity_use ----
h(g(_)) == g(1)
k(m(_, _)) == m(2, 3)
a == h(LAMBDA x : x)
b == k(a!1)
====
