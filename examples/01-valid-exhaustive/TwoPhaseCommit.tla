---- MODULE TwoPhaseCommit ----
EXTENDS Naturals

CONSTANTS RM

VARIABLES rmState, tmState, tmPrepared

vars == <<rmState, tmState, tmPrepared>>

Init ==
    /\ rmState = [r \in RM |-> "working"]
    /\ tmState = "init"
    /\ tmPrepared = {}

RMPrepare(r) ==
    /\ rmState[r] = "working"
    /\ rmState' = [rmState EXCEPT ![r] = "prepared"]
    /\ UNCHANGED <<tmState, tmPrepared>>

RMChooseToAbort(r) ==
    /\ rmState[r] = "working"
    /\ rmState' = [rmState EXCEPT ![r] = "aborted"]
    /\ UNCHANGED <<tmState, tmPrepared>>

TMRcvPrepared(r) ==
    /\ tmState = "init"
    /\ rmState[r] = "prepared"
    /\ tmPrepared' = tmPrepared \cup {r}
    /\ UNCHANGED <<rmState, tmState>>

TMCommit ==
    /\ tmState = "init"
    /\ tmPrepared = RM
    /\ tmState' = "committed"
    /\ UNCHANGED <<rmState, tmPrepared>>

TMAbort ==
    /\ tmState = "init"
    /\ \E r \in RM : rmState[r] = "aborted"
    /\ tmState' = "aborted"
    /\ UNCHANGED <<rmState, tmPrepared>>

RMRcvCommit(r) ==
    /\ tmState = "committed"
    /\ rmState[r] # "committed"
    /\ rmState' = [rmState EXCEPT ![r] = "committed"]
    /\ UNCHANGED <<tmState, tmPrepared>>

RMRcvAbort(r) ==
    /\ tmState = "aborted"
    /\ rmState[r] # "aborted"
    /\ rmState' = [rmState EXCEPT ![r] = "aborted"]
    /\ UNCHANGED <<tmState, tmPrepared>>

Terminated ==
    /\ \A r \in RM : rmState[r] \in {"committed", "aborted"}
    /\ UNCHANGED vars

Next ==
    \/ TMCommit
    \/ TMAbort
    \/ Terminated
    \/ \E r \in RM :
        \/ RMPrepare(r)
        \/ RMChooseToAbort(r)
        \/ TMRcvPrepared(r)
        \/ RMRcvCommit(r)
        \/ RMRcvAbort(r)

TypeOK ==
    /\ rmState \in [RM -> {"working", "prepared", "committed", "aborted"}]
    /\ tmState \in {"init", "committed", "aborted"}
    /\ tmPrepared \subseteq RM

TCConsistent ==
    \A r1, r2 \in RM : ~(rmState[r1] = "committed" /\ rmState[r2] = "aborted")
====
