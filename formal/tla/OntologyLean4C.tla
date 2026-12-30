---- MODULE OntologyLean4C ----
EXTENDS Naturals

CONSTANTS BugSoundnessLie, BugTypeConflict, BugPartialProved

VARIABLES
    varKind,
    formulaTranslated,
    negUnsat,
    autoDischarged,
    pendingCount,
    concreteProved

vars == <<varKind, formulaTranslated, negUnsat, autoDischarged, pendingCount, concreteProved>>

VarKinds == {"Int", "Bool", "Str", "Conflict", "Unsupported"}

Init ==
    /\ varKind \in VarKinds
    /\ formulaTranslated \in BOOLEAN
    /\ negUnsat \in BOOLEAN
    /\ autoDischarged =
        (IF BugSoundnessLie
         THEN formulaTranslated
         ELSE formulaTranslated /\ negUnsat)
    /\ pendingCount = (IF autoDischarged THEN 0 ELSE 1)
    /\ concreteProved =
        (IF BugPartialProved
         THEN TRUE
         ELSE pendingCount = 0 /\ formulaTranslated)
    /\ (BugTypeConflict \/ (formulaTranslated => varKind \in {"Int", "Bool", "Str"}))

Next == UNCHANGED vars

InvNoSoundnessLie ==
    autoDischarged => negUnsat

InvTypeSafety ==
    formulaTranslated => varKind \in {"Int", "Bool", "Str"}

InvTotalObligations ==
    concreteProved => (pendingCount = 0 /\ formulaTranslated)
====
