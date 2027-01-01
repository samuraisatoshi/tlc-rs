---- MODULE TraceValidateFrontier ----
EXTENDS Naturals

CONSTANTS
    RequireExactEq,
    GuardDroppedInvVar,
    GuardZeroAction,
    GuardFrontierCap,
    DroppedInvVar,
    ZeroActions,
    FrontierTruncated

VARIABLES step, frontier_has_good, decided, verdict

vars == <<step, frontier_has_good, decided, verdict>>

Init ==
    /\ step = 0
    /\ frontier_has_good = TRUE
    /\ decided = FALSE
    /\ verdict = "pending"

Step ==
    /\ step = 0
    /\ ~decided
    /\ step' = 1
    /\ frontier_has_good' = IF RequireExactEq THEN TRUE ELSE FALSE
    /\ UNCHANGED <<decided, verdict>>

Decide ==
    /\ step = 1
    /\ ~decided
    /\ UNCHANGED <<step, frontier_has_good>>
    /\ decided' = TRUE
    /\ verdict' =
        IF DroppedInvVar /\ GuardDroppedInvVar THEN "refused_unsound"
        ELSE IF ZeroActions /\ GuardZeroAction THEN "refused_vacuous"
        ELSE IF FrontierTruncated /\ GuardFrontierCap THEN "inconclusive_bounded"
        ELSE IF frontier_has_good THEN "valid_prefix"
        ELSE "invalid_trace"

Next == Step \/ Decide

Spec == Init /\ [][Next]_vars

TypeOK ==
    /\ step \in 0..1
    /\ frontier_has_good \in BOOLEAN
    /\ decided \in BOOLEAN
    /\ verdict \in {"pending", "refused_unsound", "refused_vacuous", "inconclusive_bounded", "valid_prefix", "invalid_trace"}

SoundTraceFrontier ==
    /\ (decided /\ verdict = "valid_prefix") =>
        (~DroppedInvVar /\ ~ZeroActions /\ ~FrontierTruncated)
    /\ (decided /\ verdict = "invalid_trace") => FALSE
====
