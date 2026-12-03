---- MODULE expr_label_ref_args ----
a(x) == l(x) :: x
b == a(1)!l(2)
====
