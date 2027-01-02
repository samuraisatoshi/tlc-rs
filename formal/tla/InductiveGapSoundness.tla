---- MODULE InductiveGapSoundness ----
EXTENDS Naturals

CONSTANT bug_mode

VARIABLES
    domain_exact,
    has_constraint,
    lossy_view,
    symmetry_active,
    orbit_lookup_used,
    truncated,
    queue_empty,
    cti_reached,
    verdict

vars == <<domain_exact, has_constraint, lossy_view, symmetry_active, orbit_lookup_used, truncated, queue_empty, cti_reached, verdict>>

Init ==
    /\ domain_exact \in BOOLEAN
    /\ has_constraint \in BOOLEAN
    /\ lossy_view \in BOOLEAN
    /\ symmetry_active \in BOOLEAN
    /\ orbit_lookup_used \in BOOLEAN
    /\ truncated \in BOOLEAN
    /\ queue_empty \in BOOLEAN
    /\ cti_reached \in BOOLEAN
    /\ verdict = "PENDING"

ConstraintOk == (bug_mode = "skip_constraint_guard") \/ ~has_constraint
ViewOk == (bug_mode = "skip_view_guard") \/ ~lossy_view
DomainOk == (bug_mode = "skip_domain_guard") \/ domain_exact
OrbitOk == (bug_mode = "skip_orbit_lookup") \/ (symmetry_active => orbit_lookup_used)
CompleteOk == (bug_mode = "ignore_truncation") \/ (~truncated /\ queue_empty)

Decide ==
    /\ verdict = "PENDING"
    /\ verdict' =
        IF cti_reached THEN "REACHABLE_BUG"
        ELSE IF ConstraintOk /\ ViewOk /\ DomainOk /\ OrbitOk /\ CompleteOk THEN "UNREACHABLE_EXHAUSTIVE"
        ELSE "UNKNOWN_BOUNDED"
    /\ UNCHANGED <<domain_exact, has_constraint, lossy_view, symmetry_active, orbit_lookup_used, truncated, queue_empty, cti_reached>>

Next == Decide

Spec == Init /\ [][Next]_vars

TypeOK ==
    /\ domain_exact \in BOOLEAN
    /\ has_constraint \in BOOLEAN
    /\ lossy_view \in BOOLEAN
    /\ symmetry_active \in BOOLEAN
    /\ orbit_lookup_used \in BOOLEAN
    /\ truncated \in BOOLEAN
    /\ queue_empty \in BOOLEAN
    /\ cti_reached \in BOOLEAN
    /\ verdict \in {"PENDING", "REACHABLE_BUG", "UNREACHABLE_EXHAUSTIVE", "UNKNOWN_BOUNDED"}

SoundnessInv ==
    /\ (verdict = "UNREACHABLE_EXHAUSTIVE") => (~cti_reached /\ domain_exact /\ ~has_constraint /\ ~lossy_view /\ ~truncated /\ queue_empty /\ (symmetry_active => orbit_lookup_used))
    /\ (verdict = "REACHABLE_BUG") => cti_reached
====
