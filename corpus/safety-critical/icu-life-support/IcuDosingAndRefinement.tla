---- MODULE IcuDosingAndRefinement ----
EXTENDS Naturals, Reals

CONSTANTS MUTANT

VARIABLES phase, bolusMcg, netDose, lineFlushed, overdoseAlarm, doseMcg

vars == <<phase, bolusMcg, netDose, lineFlushed, overdoseAlarm, doseMcg>>

Init ==
    /\ phase = "ready"
    /\ bolusMcg = 120
    /\ netDose = 40
    /\ lineFlushed = TRUE
    /\ overdoseAlarm = FALSE
    /\ doseMcg = IF MUTANT = "m7_overdose_fraction" THEN 101 ELSE 100

BolusStep ==
    /\ phase = "ready"
    /\ phase' = "infused"
    /\ bolusMcg' = bolusMcg - 40
    /\ UNCHANGED <<netDose, lineFlushed, overdoseAlarm, doseMcg>>

FlushLineStep ==
    /\ phase = "infused"
    /\ phase' = "complete"
    /\ lineFlushed' = IF MUTANT = "m5_unflushed_bolus" THEN FALSE ELSE TRUE
    /\ overdoseAlarm' = IF MUTANT = "m6_unsound_clinical_refinement" THEN TRUE ELSE FALSE
    /\ UNCHANGED <<bolusMcg, netDose, doseMcg>>

AtomicBolusFlush == BolusStep \cdot FlushLineStep

ReorderDosingNext ==
    /\ phase = "ready"
    /\ netDose' = bolusMcg' \div 2
    /\ bolusMcg' = bolusMcg - 40
    /\ phase' = "complete"
    /\ lineFlushed' = TRUE
    /\ overdoseAlarm' = FALSE
    /\ UNCHANGED doseMcg

NextAtomic ==
    AtomicBolusFlush \/ (phase = "complete" /\ UNCHANGED vars)

NextReorder ==
    ReorderDosingNext \/ (phase = "complete" /\ UNCHANGED vars)

SafeDosingInv ==
    phase = "complete" => (netDose >= 40 /\ lineFlushed)

ExactVasopressorDoseQ ==
    (doseMcg / 3) + (doseMcg / 6) <= 50

AbstractClinicalSafety ==
    \EE patientSafe :
        /\ patientSafe \in {0, 1}
        /\ patientSafe = 1
        /\ [][(patientSafe' = patientSafe) \/ (phase' = "complete" /\ ~overdoseAlarm' /\ patientSafe' = 1)]_<<patientSafe, phase, overdoseAlarm>>
        /\ [](phase = "complete" => (~overdoseAlarm /\ patientSafe = 1))

====
