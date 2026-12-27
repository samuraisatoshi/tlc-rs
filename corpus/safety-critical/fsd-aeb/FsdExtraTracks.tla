---- MODULE FsdExtraTracks ----
EXTENDS Naturals

CONSTANTS MUTANT

VARIABLES phase, brakeBar, hazardOn, lockMargin, armed

vars == <<phase, brakeBar, hazardOn, lockMargin, armed>>

Init ==
    /\ phase = "moving"
    /\ brakeBar = 120
    /\ hazardOn = FALSE
    /\ lockMargin = 40
    /\ armed = TRUE

BrakeApply ==
    /\ phase = "moving"
    /\ phase' = "braking"
    /\ brakeBar' = brakeBar - 40
    /\ UNCHANGED <<hazardOn, lockMargin, armed>>

HazardLatch ==
    /\ phase = "braking"
    /\ phase' = "stopped"
    /\ hazardOn' = TRUE
    /\ lockMargin' = IF MUTANT = "m6_atomic_brake_drop" THEN 0 ELSE lockMargin
    /\ armed' = IF MUTANT = "m7_refinement_brake_unlock" THEN TRUE ELSE FALSE
    /\ UNCHANGED brakeBar

AtomicStop == BrakeApply \cdot HazardLatch

ReorderBrakeNext ==
    /\ phase = "moving"
    /\ lockMargin' = brakeBar' \div 2
    /\ brakeBar' = brakeBar - 40
    /\ phase' = "stopped"
    /\ hazardOn' = TRUE
    /\ armed' = FALSE

NextAtomic ==
    AtomicStop \/ (phase = "stopped" /\ UNCHANGED vars)

NextReorder ==
    ReorderBrakeNext \/ (phase = "stopped" /\ UNCHANGED vars)

AtomicBrakeSafety ==
    phase = "stopped" => (lockMargin >= 40 /\ ~armed)

AbstractStopSafe ==
    \EE safeStop :
        /\ safeStop \in {0, 1}
        /\ safeStop = 1
        /\ [][(safeStop' = safeStop) \/ (phase' = "stopped" /\ ~armed' /\ safeStop' = 1)]_<<safeStop, phase, armed>>
        /\ [](phase = "stopped" => (~armed /\ safeStop = 1))

====
