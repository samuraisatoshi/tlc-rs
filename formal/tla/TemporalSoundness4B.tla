---- MODULE TemporalSoundness4B ----
EXTENDS Naturals, FiniteSets

CONSTANTS BugSkipActionEdge, BugAllowCircularLiveness, BugSkipMinimality

VARIABLES
    core,
    actionOk,
    edgeAccepted,
    hasLivenessCycle,
    agAccepted

vars == <<core, actionOk, edgeAccepted, hasLivenessCycle, agAccepted>>

Assumptions == {1, 2, 3}

Unsat(S) == ({1, 2} \subseteq S)

MinimalUnsat(S) ==
    /\ Unsat(S)
    /\ \A x \in S : ~Unsat(S \ {x})

CoreCandidates ==
    IF BugSkipMinimality
    THEN {S \in SUBSET Assumptions : Unsat(S)}
    ELSE {S \in SUBSET Assumptions : MinimalUnsat(S)}

Init ==
    /\ core \in CoreCandidates
    /\ actionOk \in BOOLEAN
    /\ edgeAccepted = (IF BugSkipActionEdge THEN TRUE ELSE actionOk)
    /\ hasLivenessCycle \in BOOLEAN
    /\ agAccepted = (IF BugAllowCircularLiveness THEN TRUE ELSE ~hasLivenessCycle)

Next == UNCHANGED vars

CausalCoreIsMinimalAndUnsat ==
    /\ Unsat(core)
    /\ \A x \in core : ~Unsat(core \ {x})

ActionTableauEdgeSound ==
    edgeAccepted => actionOk

ModularLivenessCycleRejected ==
    hasLivenessCycle => ~agAccepted
====
