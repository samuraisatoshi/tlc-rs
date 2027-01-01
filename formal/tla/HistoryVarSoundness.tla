---- MODULE HistoryVarSoundness ----
EXTENDS Naturals

CONSTANTS CheckZeroRead, CheckTotalAssign, ForbidMetaClauses

VARIABLES decided, shape, accepted, refused

vars == <<decided, shape, accepted, refused>>

Shapes == {"valid_total", "partial_guard", "orig_reads_h", "in_meta_clause"}

Init ==
    /\ decided = FALSE
    /\ shape = "none"
    /\ accepted = FALSE
    /\ refused = FALSE

Evaluate(cand) ==
    /\ ~decided
    /\ LET zeroReadOk == IF CheckZeroRead THEN cand # "orig_reads_h" ELSE TRUE
           totalAssignOk == IF CheckTotalAssign THEN cand # "partial_guard" ELSE TRUE
           metaOk == IF ForbidMetaClauses THEN cand # "in_meta_clause" ELSE TRUE
           sound == zeroReadOk /\ totalAssignOk /\ metaOk
       IN /\ decided' = TRUE
          /\ shape' = cand
          /\ accepted' = sound
          /\ refused' = ~sound

Next == \E s \in Shapes : Evaluate(s)

Spec == Init /\ [][Next]_vars

TypeOK ==
    /\ decided \in BOOLEAN
    /\ shape \in Shapes \cup {"none"}
    /\ accepted \in BOOLEAN
    /\ refused \in BOOLEAN

SoundHistoryCheck ==
    (decided /\ accepted) => (shape = "valid_total")
====
