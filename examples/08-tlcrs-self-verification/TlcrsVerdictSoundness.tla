---- MODULE TlcrsVerdictSoundness ----
EXTENDS Naturals

CONSTANT BuggyClassifier

Outcomes == {"EXHAUSTIVE_OK", "CHATTY_EXHAUSTIVE_OK", "EARLY_TLCSET_EXIT", "PREPARE_ERROR"}

VARIABLES
    phase,
    scenario,
    exitCode,
    queueLeft,
    headHasFooter,
    tailHasFooter,
    emittedBytes,
    verdictProof

vars == <<
    phase, scenario, exitCode, queueLeft,
    headHasFooter, tailHasFooter, emittedBytes, verdictProof
>>

Init ==
    /\ phase = "run"
    /\ scenario \in Outcomes
    /\ exitCode = 0
    /\ queueLeft = 0
    /\ headHasFooter = FALSE
    /\ tailHasFooter = FALSE
    /\ emittedBytes = 0
    /\ verdictProof = FALSE

ExecuteEngine ==
    /\ phase = "run"
    /\ CASE scenario = "EXHAUSTIVE_OK" ->
            /\ exitCode' = 0
            /\ queueLeft' = 0
            /\ headHasFooter' = TRUE
            /\ tailHasFooter' = TRUE
         [] scenario = "CHATTY_EXHAUSTIVE_OK" ->
            /\ exitCode' = 0
            /\ queueLeft' = 0
            /\ headHasFooter' = FALSE
            /\ tailHasFooter' = TRUE
         [] scenario = "EARLY_TLCSET_EXIT" ->
            /\ exitCode' = 0
            /\ queueLeft' = 1
            /\ headHasFooter' = TRUE
            /\ tailHasFooter' = TRUE
         [] scenario = "PREPARE_ERROR" ->
            /\ exitCode' = 1
            /\ queueLeft' = 0
            /\ headHasFooter' = FALSE
            /\ tailHasFooter' = FALSE
    /\ phase' = "emit"
    /\ UNCHANGED <<scenario, emittedBytes, verdictProof>>

EmitReport ==
    /\ phase = "emit"
    /\ IF BuggyClassifier
       THEN /\ emittedBytes' = IF scenario = "PREPARE_ERROR" THEN 0 ELSE 120
            /\ verdictProof' = (exitCode = 0 /\ headHasFooter)
       ELSE /\ emittedBytes' = 120
            /\ verdictProof' = (exitCode = 0 /\ (headHasFooter \/ tailHasFooter) /\ queueLeft = 0)
    /\ phase' = "done"
    /\ UNCHANGED <<scenario, exitCode, queueLeft, headHasFooter, tailHasFooter>>

Completed ==
    /\ phase = "done"
    /\ UNCHANGED vars

Next ==
    \/ ExecuteEngine
    \/ EmitReport
    \/ Completed

ProofImpliesZeroQueue ==
    (phase = "done" /\ verdictProof) => (exitCode = 0 /\ queueLeft = 0)

ChattyExhaustiveStillProves ==
    (phase = "done" /\ scenario = "CHATTY_EXHAUSTIVE_OK") => verdictProof

NeverSilentZeroByteOutput ==
    phase = "done" => emittedBytes > 0
====
