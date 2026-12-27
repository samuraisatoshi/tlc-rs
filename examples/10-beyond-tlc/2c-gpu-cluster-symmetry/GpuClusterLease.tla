---- MODULE GpuClusterLease ----
EXTENDS Integers, TLC

CONSTANTS g1, g2
Nodes == {g1, g2}
Sym == Permutations(Nodes)
Other(n) == CHOOSE m \in Nodes \ {n} : TRUE

VARIABLES owner, epoch
vars == <<owner, epoch>>

Init ==
    /\ owner \in Nodes
    /\ epoch = 0

SwapLease ==
    /\ \/ (epoch = 0 /\ epoch' = 1 /\ owner' = owner)
       \/ (epoch = 1 /\ epoch' = 0 /\ owner' = owner)
       \/ (epoch = 1 /\ epoch' = 0 /\ owner' = Other(owner))

HoldLease ==
    /\ owner' = owner
    /\ epoch' = epoch

SpecBug == Init /\ [][SwapLease]_vars /\ WF_vars(SwapLease)
SpecOk  == Init /\ [][HoldLease]_vars /\ WF_vars(HoldLease)

EventualStability == <>[][owner' = owner]_vars
====
