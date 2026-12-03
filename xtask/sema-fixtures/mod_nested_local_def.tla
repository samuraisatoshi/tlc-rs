---- MODULE mod_nested_local_def ----
---- MODULE A ----
LOCAL f == 1
g == f
====
INSTANCE A
h == g
i == f
====
