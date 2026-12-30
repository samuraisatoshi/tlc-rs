---- MODULE FlatCompileBudget ----
EXTENDS Naturals

CONSTANTS BUG_UNBOUNDED_SUBSET, BUG_UNBUDGETED_COMPILE

VARIABLES phase, autoMode, boundExceedsCap, budgetExpired, compiledFlat, fellBackInterp, hung

vars == <<phase, autoMode, boundExceedsCap, budgetExpired, compiledFlat, fellBackInterp, hung>>

Init ==
    /\ phase = 0
    /\ autoMode = FALSE
    /\ boundExceedsCap = FALSE
    /\ budgetExpired = FALSE
    /\ compiledFlat = FALSE
    /\ fellBackInterp = FALSE
    /\ hung = FALSE

Configure(am, exc, exp) ==
    /\ phase = 0
    /\ phase' = 1
    /\ autoMode' = am
    /\ boundExceedsCap' = exc
    /\ budgetExpired' = exp
    /\ compiledFlat' = FALSE
    /\ fellBackInterp' = FALSE
    /\ hung' = FALSE

Compile ==
    /\ phase = 1
    /\ phase' = 2
    /\ UNCHANGED <<autoMode, boundExceedsCap, budgetExpired>>
    /\ LET subsetHang == boundExceedsCap /\ BUG_UNBOUNDED_SUBSET
           budgetHang == autoMode /\ budgetExpired /\ BUG_UNBUDGETED_COMPILE
           mustFallback == (boundExceedsCap /\ ~BUG_UNBOUNDED_SUBSET)
                           \/ (autoMode /\ budgetExpired /\ ~BUG_UNBUDGETED_COMPILE)
       IN /\ hung' = (subsetHang \/ budgetHang)
          /\ fellBackInterp' = (~(subsetHang \/ budgetHang) /\ mustFallback)
          /\ compiledFlat' = (~(subsetHang \/ budgetHang) /\ ~mustFallback)

Next ==
    \/ \E am, exc, exp \in BOOLEAN : Configure(am, exc, exp)
    \/ Compile

InvNeverHangs ==
    ~hung

InvLargeSubsetFallsBack ==
    (phase = 2 /\ boundExceedsCap) => (fellBackInterp /\ ~compiledFlat /\ ~hung)

InvAutoBudgetFallsBack ==
    (phase = 2 /\ autoMode /\ budgetExpired) => (fellBackInterp /\ ~compiledFlat /\ ~hung)

InvOutcomeExclusive ==
    ~(compiledFlat /\ fellBackInterp)
====
