---- MODULE expr_level_wf_temporal ----
VARIABLE x
a == WF_x([]x)
b == WF_([]x)(TRUE)
====
