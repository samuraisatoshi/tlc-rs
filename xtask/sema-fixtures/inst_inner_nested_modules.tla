---- MODULE inst_inner_nested_modules ----
---- MODULE Hi ----
---- MODULE Lo ----
CONSTANT K
f == K
====
INSTANCE Lo WITH K <- 1
g == f
====
INSTANCE Hi
h == g
====
