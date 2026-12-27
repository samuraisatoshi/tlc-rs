---- MODULE BoosterAbortClosure ----
EXTENDS Naturals

VARIABLES phase, ftsArmed
vars == <<phase, ftsArmed>>

Init ==
    /\ phase = "pad"
    /\ ftsArmed = TRUE

Liftoff ==
    /\ phase = "pad"
    /\ phase' = "ascent"
    /\ ftsArmed' = TRUE

NominalMeco ==
    /\ phase = "ascent"
    /\ phase' = "meco"
    /\ ftsArmed' = FALSE

FtsAbort ==
    /\ phase = "ascent"
    /\ ftsArmed = TRUE
    /\ phase' = "fts_abort"
    /\ ftsArmed' = FALSE

Land ==
    /\ phase = "meco"
    /\ phase' = "landed"
    /\ UNCHANGED ftsArmed

Terminal ==
    /\ phase \in {"landed", "fts_abort"}
    /\ UNCHANGED vars

Next == Liftoff \/ NominalMeco \/ FtsAbort \/ Land \/ Terminal

UnclosedSpec == Init /\ [][Next]_vars /\ <>(phase = "landed")
ClosedSpec   == Init /\ [][Next]_vars /\ WF_vars(Liftoff) /\ WF_vars(NominalMeco) /\ WF_vars(Land)
MissionEnds  == <>(phase \in {"landed", "fts_abort"})
====
