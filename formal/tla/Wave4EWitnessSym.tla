---- MODULE Wave4EWitnessSym ----
EXTENDS Naturals

CONSTANTS BugUnsafeView, BugFalseRefute, BugChooseQuotient

VARIABLES
    hasView,
    viewConflict,
    cegisFound,
    witnessVerified,
    lassoFound,
    lassoUnsatCert,
    hasNonSymOp,
    groupClosed,
    subgroupClosed,
    useCoset,
    eeStatus

vars == <<
    hasView, viewConflict, cegisFound, witnessVerified,
    lassoFound, lassoUnsatCert, hasNonSymOp,
    groupClosed, subgroupClosed, useCoset, eeStatus
>>

Init ==
    /\ hasView \in BOOLEAN
    /\ viewConflict \in BOOLEAN
    /\ cegisFound \in BOOLEAN
    /\ witnessVerified \in BOOLEAN
    /\ lassoFound \in BOOLEAN
    /\ lassoUnsatCert \in BOOLEAN
    /\ hasNonSymOp \in BOOLEAN
    /\ groupClosed \in BOOLEAN
    /\ subgroupClosed \in BOOLEAN
    /\ useCoset =
        (groupClosed /\ subgroupClosed /\ (BugChooseQuotient \/ ~hasNonSymOp))
    /\ eeStatus =
        (IF hasView /\ viewConflict /\ ~BugUnsafeView THEN "Refused"
         ELSE IF cegisFound /\ witnessVerified THEN "Verified"
         ELSE IF lassoFound /\ (BugFalseRefute \/ lassoUnsatCert) THEN "Refuted"
         ELSE "Inconclusive")

Next == UNCHANGED vars

InvNoUnsoundCegis ==
    eeStatus = "Verified" =>
        (cegisFound /\ witnessVerified /\ (~hasView \/ ~viewConflict))

InvViewBisim ==
    (hasView /\ viewConflict) => (eeStatus = "Refused")

InvNoFalseRefutation ==
    eeStatus = "Refuted" =>
        (lassoFound /\ lassoUnsatCert /\ (~hasView \/ ~viewConflict))

InvCosetSubgroup ==
    useCoset => (groupClosed /\ subgroupClosed /\ ~hasNonSymOp)
====
