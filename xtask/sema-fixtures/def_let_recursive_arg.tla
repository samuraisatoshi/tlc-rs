---- MODULE def_let_recursive_arg ----
f == LET RECURSIVE g(_)
 g(a) == a IN g(1)
====
