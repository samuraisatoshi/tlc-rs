---- MODULE TlcrsVerdictSoundness ----
EXTENDS Naturals

CONSTANT BuggyClassifier

Outcomes == {
    "EXHAUSTIVE_OK",
    "CHATTY_EXHAUSTIVE_OK",
    "EARLY_TLCSET_EXIT",
    "INVARIANT_COUNTEREXAMPLE",
    "PREPARE_ERROR"
}

VARIABLES
    phase,
    scenario,
    exitCode,
    queueLeft,
    traceSteps,
    deadActions,
    headHasFooter,
    tailHasFooter,
    emittedBytes,
    verdictProof,
    coachProof,
    jsonProof,
    tsvStepCount,
    jsonStepCount,
    tsvDeadCount,
    jsonDeadCount

vars == <<
    phase, scenario, exitCode, queueLeft, traceSteps, deadActions,
    headHasFooter, tailHasFooter, emittedBytes,
    verdictProof, coachProof, jsonProof,
    tsvStepCount, jsonStepCount, tsvDeadCount, jsonDeadCount
>>

Init ==
    /\ phase = "run"
    /\ scenario \in Outcomes
    /\ exitCode = 0
    /\ queueLeft = 0
    /\ traceSteps = 0
    /\ deadActions = 0
    /\ headHasFooter = FALSE
    /\ tailHasFooter = FALSE
    /\ emittedBytes = 0
    /\ verdictProof = FALSE
    /\ coachProof = FALSE
    /\ jsonProof = FALSE
    /\ tsvStepCount = 0
    /\ jsonStepCount = 0
    /\ tsvDeadCount = 0
    /\ jsonDeadCount = 0

ExecuteEngine ==
    /\ phase = "run"
    /\ CASE scenario = "EXHAUSTIVE_OK" ->
            /\ exitCode' = 0
            /\ queueLeft' = 0
            /\ traceSteps' = 0
            /\ deadActions' = 0
            /\ headHasFooter' = TRUE
            /\ tailHasFooter' = TRUE
         [] scenario = "CHATTY_EXHAUSTIVE_OK" ->
            /\ exitCode' = 0
            /\ queueLeft' = 0
            /\ traceSteps' = 0
            /\ deadActions' = 1
            /\ headHasFooter' = FALSE
            /\ tailHasFooter' = TRUE
         [] scenario = "EARLY_TLCSET_EXIT" ->
            /\ exitCode' = 0
            /\ queueLeft' = 1
            /\ traceSteps' = 0
            /\ deadActions' = 0
            /\ headHasFooter' = TRUE
            /\ tailHasFooter' = TRUE
         [] scenario = "INVARIANT_COUNTEREXAMPLE" ->
            /\ exitCode' = 12
            /\ queueLeft' = 4
            /\ traceSteps' = 30
            /\ deadActions' = 0
            /\ headHasFooter' = FALSE
            /\ tailHasFooter' = FALSE
         [] scenario = "PREPARE_ERROR" ->
            /\ exitCode' = 1
            /\ queueLeft' = 0
            /\ traceSteps' = 0
            /\ deadActions' = 0
            /\ headHasFooter' = FALSE
            /\ tailHasFooter' = FALSE
    /\ phase' = "emit"
    /\ UNCHANGED <<
        scenario, emittedBytes, verdictProof, coachProof, jsonProof,
        tsvStepCount, jsonStepCount, tsvDeadCount, jsonDeadCount
       >>

EmitReport ==
    /\ phase = "emit"
    /\ IF BuggyClassifier
       THEN /\ emittedBytes' = IF scenario = "PREPARE_ERROR" THEN 0 ELSE 120
            /\ verdictProof' = (exitCode = 0 /\ headHasFooter)
            /\ coachProof' = (exitCode = 0)
            /\ jsonProof' = (exitCode = 0 /\ tailHasFooter)
            /\ tsvStepCount' = IF traceSteps > 24 THEN 24 ELSE traceSteps
            /\ jsonStepCount' = traceSteps
            /\ tsvDeadCount' = deadActions
            /\ jsonDeadCount' = 0
       ELSE LET canonicalProof ==
                    exitCode = 0 /\ (headHasFooter \/ tailHasFooter) /\ queueLeft = 0
            IN  /\ emittedBytes' = 120
                /\ verdictProof' = canonicalProof
                /\ coachProof' = canonicalProof
                /\ jsonProof' = canonicalProof
                /\ tsvStepCount' = traceSteps
                /\ jsonStepCount' = traceSteps
                /\ tsvDeadCount' = deadActions
                /\ jsonDeadCount' = deadActions
    /\ phase' = "done"
    /\ UNCHANGED <<scenario, exitCode, queueLeft, traceSteps, deadActions, headHasFooter, tailHasFooter>>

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

CrossChannelParity ==
    phase = "done" =>
        /\ verdictProof = coachProof
        /\ verdictProof = jsonProof
        /\ tsvStepCount = jsonStepCount
        /\ tsvDeadCount = jsonDeadCount
====
