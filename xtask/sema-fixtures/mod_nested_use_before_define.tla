---- MODULE mod_nested_use_before_define ----
---- MODULE B ----
EXTENDS A
====
---- MODULE A ----
f == 1
====

====
