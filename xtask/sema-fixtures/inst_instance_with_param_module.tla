---- MODULE inst_instance_with_param_module ----
---- MODULE Inner ----
CONSTANT K
VARIABLE v
op(a) == a + K
val == v
LOCAL hidden == 1
====
I == INSTANCE Inner WITH K <- 1, v <- 2
INSTANCE Naturals WITH Nat <- 3
====
