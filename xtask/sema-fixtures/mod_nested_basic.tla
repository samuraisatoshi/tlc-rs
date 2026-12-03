---- MODULE mod_nested_basic ----
---- MODULE Inner ----
CONSTANT C
f == C
====
INSTANCE Inner WITH C <- 1
====
