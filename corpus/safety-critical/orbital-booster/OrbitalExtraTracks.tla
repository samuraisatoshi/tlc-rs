---- MODULE OrbitalExtraTracks ----
EXTENDS Naturals, Reals

CONSTANTS MUTANT

VARIABLES stage, fuelA, fuelB, margin, armed

vars == <<stage, fuelA, fuelB, margin, armed>>

Init ==
    /\ stage = "ascent"
    /\ fuelA = 600
    /\ fuelB = 300
    /\ margin = 100
    /\ armed = TRUE

StepBurn1 ==
    /\ stage = "ascent"
    /\ stage' = "entry"
    /\ fuelA' = fuelA - 300
    /\ UNCHANGED <<fuelB, margin, armed>>

StepBurn2 ==
    /\ stage = "entry"
    /\ stage' = "landed"
    /\ fuelB' = fuelB - 150
    /\ margin' = IF MUTANT = "m5_atomic_margin_drop" THEN 0 ELSE margin
    /\ armed' = IF MUTANT = "m6_refinement_armed" THEN TRUE ELSE FALSE
    /\ UNCHANGED fuelA

AtomicLanding == StepBurn1 \cdot StepBurn2

ReorderConjunctNext ==
    /\ stage = "ascent"
    /\ margin' = fuelA' \div 3
    /\ fuelA' = fuelA - 300
    /\ stage' = "landed"
    /\ armed' = FALSE
    /\ UNCHANGED fuelB

NextAtomic ==
    AtomicLanding \/ (stage = "landed" /\ UNCHANGED vars)

NextReorder ==
    ReorderConjunctNext \/ (stage = "landed" /\ UNCHANGED vars)

AtomicSafety ==
    stage = "landed" => (margin >= 100 /\ ~armed)

ExactFuelQ ==
    IF MUTANT = "m7_rational_underflow"
    THEN (fuelA / 3) + (fuelA / 6) = (2 * fuelA) / 3
    ELSE (fuelA / 3) + (fuelA / 6) = fuelA / 2

AbstractFlightSafe ==
    \EE safeFlag :
        /\ safeFlag \in {0, 1}
        /\ safeFlag = 1
        /\ [][(safeFlag' = safeFlag) \/ (stage' = "landed" /\ ~armed' /\ safeFlag' = 1)]_<<safeFlag, stage, armed>>
        /\ [](stage = "landed" => (~armed /\ safeFlag = 1))

====
