---- MODULE sel_case ----
a == CASE TRUE -> 1 [] FALSE -> 2
b == a!1!2
c == a!2!1
d == a!1
e == a!3!1
f == a!1!3
====
