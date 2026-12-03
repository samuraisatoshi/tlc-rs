---- MODULE expr_label_param_leibniz ----
f(a) == l2 :: a'
g(a) == a'
h(a) == l2 :: ENABLED a
i(a) == ENABLED a
====
