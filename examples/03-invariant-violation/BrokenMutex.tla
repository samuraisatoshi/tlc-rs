---- MODULE BrokenMutex ----
EXTENDS Naturals

CONSTANTS Proc

VARIABLES pc, lockFree

Init ==
    /\ pc = [p \in Proc |-> "idle"]
    /\ lockFree = TRUE

ObserveFree(p) ==
    /\ pc[p] = "idle"
    /\ lockFree = TRUE
    /\ pc' = [pc EXCEPT ![p] = "entering"]
    /\ UNCHANGED lockFree

EnterCS(p) ==
    /\ pc[p] = "entering"
    /\ lockFree' = FALSE
    /\ pc' = [pc EXCEPT ![p] = "cs"]

ExitCS(p) ==
    /\ pc[p] = "cs"
    /\ lockFree' = TRUE
    /\ pc' = [pc EXCEPT ![p] = "idle"]

Next ==
    \E p \in Proc :
        \/ ObserveFree(p)
        \/ EnterCS(p)
        \/ ExitCS(p)

MutualExclusion ==
    \A p, q \in Proc : (pc[p] = "cs" /\ pc[q] = "cs") => p = q
====
