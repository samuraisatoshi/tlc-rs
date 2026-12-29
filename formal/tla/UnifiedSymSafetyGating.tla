---- MODULE UnifiedSymSafetyGating ----
EXTENDS Naturals

CONSTANTS BUG_SAFETY_PROP_TRIGGERS_SYM_ES, BUG_SYM_FP_COLLISION_ALIASES_ORBIT

VARIABLES phase, hasSym, hasViewOrConstraint, hasLivenessProp, hasStaticClosure,
          fpCollision, symEsActive, orbitAliased

Init ==
    /\ phase = 0
    /\ hasSym = FALSE
    /\ hasViewOrConstraint = FALSE
    /\ hasLivenessProp = FALSE
    /\ hasStaticClosure = FALSE
    /\ fpCollision = FALSE
    /\ symEsActive = FALSE
    /\ orbitAliased = FALSE

Configure(sym, vc, live, sc, col) ==
    /\ phase = 0
    /\ phase' = 1
    /\ hasSym' = sym
    /\ hasViewOrConstraint' = vc
    /\ hasLivenessProp' = live
    /\ hasStaticClosure' = sc
    /\ fpCollision' = col
    /\ symEsActive' = FALSE
    /\ orbitAliased' = FALSE

Decide ==
    /\ phase = 1
    /\ phase' = 2
    /\ UNCHANGED <<hasSym, hasViewOrConstraint, hasLivenessProp, hasStaticClosure, fpCollision>>
    /\ LET canStaticClose == hasStaticClosure /\ ~hasViewOrConstraint
           needMc == ~canStaticClose
           needTrack == hasLivenessProp \/ needMc
           activate == hasSym /\ (needTrack \/ BUG_SAFETY_PROP_TRIGGERS_SYM_ES)
       IN /\ symEsActive' = activate
          /\ orbitAliased' = (activate /\ fpCollision /\ BUG_SYM_FP_COLLISION_ALIASES_ORBIT)

Next ==
    \/ \E sym, vc, live, sc, col \in BOOLEAN : Configure(sym, vc, live, sc, col)
    \/ Decide

InvSafetyOnlySkipsSymEs ==
    (phase = 2 /\ hasSym /\ ~hasViewOrConstraint /\ ~hasLivenessProp /\ hasStaticClosure)
        => ~symEsActive

InvLivenessActivatesSymEs ==
    (phase = 2 /\ hasSym /\ hasLivenessProp) => symEsActive

InvNoOrbitCollisionAliasing ==
    ~orbitAliased
====
