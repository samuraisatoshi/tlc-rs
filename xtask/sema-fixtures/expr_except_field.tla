---- MODULE expr_except_field ----
EXTENDS Naturals
r == [a |-> 1]
b == [r EXCEPT !.a = @ + 1]
====
