---- MODULE Wave4FSymbolicEngine ----
EXTENDS Naturals

CONSTANTS BugSkipBase, BugUnverifiedTrace, BugFlatCdotClassic

VARIABLES
    opaqueSpec,
    baseOk,
    stepOk,
    certVerified,
    pdrFixed,
    dbmClosed,
    dbmSafe,
    bmcTraceFound,
    bmcTraceVerified,
    extMode,
    flatCdotUsed,
    verdict

vars == <<
    opaqueSpec, baseOk, stepOk, certVerified,
    pdrFixed, dbmClosed, dbmSafe,
    bmcTraceFound, bmcTraceVerified,
    extMode, flatCdotUsed, verdict
>>

Init ==
    /\ opaqueSpec \in BOOLEAN
    /\ baseOk \in BOOLEAN
    /\ stepOk \in BOOLEAN
    /\ certVerified \in BOOLEAN
    /\ pdrFixed \in BOOLEAN
    /\ dbmClosed \in BOOLEAN
    /\ dbmSafe \in BOOLEAN
    /\ bmcTraceFound \in BOOLEAN
    /\ bmcTraceVerified \in BOOLEAN
    /\ extMode \in BOOLEAN
    /\ flatCdotUsed = (BugFlatCdotClassic \/ extMode)
    /\ verdict =
        (IF opaqueSpec THEN "Inconclusive"
         ELSE IF bmcTraceFound /\ (BugUnverifiedTrace \/ bmcTraceVerified) THEN "Refuted"
         ELSE IF certVerified /\ (((BugSkipBase \/ baseOk) /\ stepOk) \/ pdrFixed \/ (dbmClosed /\ dbmSafe))
              THEN "Proved"
         ELSE "Inconclusive")

Next == UNCHANGED vars

InvNoUnsoundProved ==
    verdict = "Proved" =>
        (~opaqueSpec /\ certVerified /\ ((baseOk /\ stepOk) \/ pdrFixed \/ (dbmClosed /\ dbmSafe)))

InvNoFalseRefuted ==
    verdict = "Refuted" =>
        (~opaqueSpec /\ bmcTraceFound /\ bmcTraceVerified)

InvFailClosedOpaque ==
    opaqueSpec => (verdict = "Inconclusive")

InvFlatCdotSafe ==
    flatCdotUsed => extMode
====
