---- MODULE InductiveProofCert4D ----
EXTENDS Naturals

CONSTANTS BugUnverifiedUnsat, BugUnverifiedCti, BugPartialProved

VARIABLES
    numInvs,
    opaqueInit,
    opaqueStep,
    droppedPremises,
    initUnsat,
    stepUnsat,
    certVerified,
    ctiVerified,
    initStatus,
    stepStatus,
    overallVerdict

vars == <<
    numInvs, opaqueInit, opaqueStep, droppedPremises,
    initUnsat, stepUnsat, certVerified, ctiVerified,
    initStatus, stepStatus, overallVerdict
>>

StatusSet == {"Proved", "Refuted", "Inconclusive"}

ObligationStatus(isOpaque, unsat, dropped, cVerified, tVerified) ==
    IF isOpaque THEN "Inconclusive"
    ELSE IF unsat THEN
        (IF BugUnverifiedUnsat \/ cVerified THEN "Proved" ELSE "Inconclusive")
    ELSE IF dropped THEN "Inconclusive"
    ELSE IF BugUnverifiedCti \/ tVerified THEN "Refuted"
    ELSE "Inconclusive"

Init ==
    /\ numInvs \in {0, 1}
    /\ opaqueInit \in BOOLEAN
    /\ opaqueStep \in BOOLEAN
    /\ droppedPremises \in BOOLEAN
    /\ initUnsat \in BOOLEAN
    /\ stepUnsat \in BOOLEAN
    /\ certVerified \in BOOLEAN
    /\ ctiVerified \in BOOLEAN
    /\ initStatus = ObligationStatus(opaqueInit, initUnsat, droppedPremises, certVerified, ctiVerified)
    /\ stepStatus = ObligationStatus(opaqueStep, stepUnsat, droppedPremises, certVerified, ctiVerified)
    /\ overallVerdict =
        (IF numInvs = 0 THEN "Refused"
         ELSE IF initStatus = "Refuted" \/ stepStatus = "Refuted" THEN "Refuted"
         ELSE IF initStatus = "Proved" /\ (BugPartialProved \/ stepStatus = "Proved") THEN "Proved"
         ELSE "Inconclusive")

Next == UNCHANGED vars

InvNoUnverifiedUnsat ==
    /\ (initStatus = "Proved" => (initUnsat /\ certVerified))
    /\ (stepStatus = "Proved" => (stepUnsat /\ certVerified))

InvNoFalseRefutation ==
    /\ (initStatus = "Refuted" => (ctiVerified /\ ~droppedPremises /\ ~opaqueInit))
    /\ (stepStatus = "Refuted" => (ctiVerified /\ ~droppedPremises /\ ~opaqueStep))

InvCompleteInductive ==
    overallVerdict = "Proved" =>
        (numInvs >= 1 /\ initStatus = "Proved" /\ stepStatus = "Proved" /\ certVerified)

InvFailClosedOpaque ==
    /\ (opaqueInit => initStatus = "Inconclusive")
    /\ (opaqueStep => stepStatus = "Inconclusive")
====
