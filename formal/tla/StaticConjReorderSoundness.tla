---- MODULE StaticConjReorderSoundness ----
EXTENDS Naturals

CONSTANT GuardAlias

VARIABLES u1, d1, d2, initBound, sub

vars == <<u1, d1, d2, initBound, sub>>

Vars == {1, 2}

Init ==
    /\ u1 \in SUBSET Vars
    /\ d1 \in SUBSET Vars
    /\ d2 \in SUBSET Vars
    /\ initBound \in SUBSET Vars
    /\ sub \in [Vars -> Vars]

Next == UNCHANGED vars

StaticMayReorder == (u1 \cap d2) # {}

IsAliased == sub[1] = sub[2]

SkipCheck ==
    /\ ~StaticMayReorder
    /\ IF GuardAlias THEN ~IsAliased ELSE TRUE

SubstSet(S) == {sub[v] : v \in S}

RuntimeNeedsReorder ==
    ((SubstSet(u1) \ initBound) \cap SubstSet(d2)) # {}

SoundSkip == SkipCheck => ~RuntimeNeedsReorder
====
