---- MODULE EEViewSoundness ----
EXTENDS Naturals

CONSTANTS CheckSpecVars, CheckIdentityView

VARIABLES decided, lastMode, accepted, refused

vars == <<decided, lastMode, accepted, refused>>

EeRefs == {"x"}
SpecRefs == {"x", "phase"}

Init ==
    /\ decided = FALSE
    /\ lastMode = "none"
    /\ accepted = FALSE
    /\ refused = FALSE

Evaluate(viewMode) ==
    /\ ~decided
    /\ LET viewSlots ==
               IF viewMode = "drop_next" THEN {"x"}
               ELSE {"x", "phase"}
           isIdentity == viewMode # "lossy"
           required ==
               IF CheckSpecVars THEN EeRefs \cup SpecRefs ELSE EeRefs
           identityOk ==
               IF CheckIdentityView THEN isIdentity ELSE TRUE
           sound == identityOk /\ required \subseteq viewSlots
       IN /\ decided' = TRUE
          /\ lastMode' = viewMode
          /\ accepted' = sound
          /\ refused' = ~sound

Next ==
    \/ Evaluate("full")
    \/ Evaluate("drop_next")
    \/ Evaluate("lossy")

Spec == Init /\ [][Next]_vars

TypeOK ==
    /\ decided \in BOOLEAN
    /\ lastMode \in {"none", "full", "drop_next", "lossy"}
    /\ accepted \in BOOLEAN
    /\ refused \in BOOLEAN

SoundView ==
    (decided /\ accepted) => (lastMode = "full")
====
