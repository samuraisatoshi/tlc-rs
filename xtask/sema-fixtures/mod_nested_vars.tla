---- MODULE mod_nested_vars ----
---- MODULE A ----
VARIABLE x
====
VARIABLE y
INSTANCE A WITH x <- y
====
