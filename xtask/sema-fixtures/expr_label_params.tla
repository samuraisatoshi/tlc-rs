---- MODULE expr_label_params ----
a(x, y) == l(x, y) :: x
b(x) == l(x) :: x
c(x) == l(y) :: x
====
