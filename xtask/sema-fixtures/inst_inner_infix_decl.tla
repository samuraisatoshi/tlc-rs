---- MODULE inst_inner_infix_decl ----
EXTENDS Sequences
---- MODULE Hi ----
CONSTANT _ + _
r == 1 + 2
====
INSTANCE Hi WITH + <- \o
====
