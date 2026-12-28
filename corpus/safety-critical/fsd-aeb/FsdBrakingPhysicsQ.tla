---- MODULE FsdBrakingPhysicsQ ----
EXTENDS Naturals, Reals

CONSTANTS MUTANT

VARIABLES speedMs, decelMs2, distM

vars == <<speedMs, decelMs2, distM>>

Init ==
    /\ speedMs = 20
    /\ decelMs2 = 6
    /\ distM = IF MUTANT = "m5_stopping_margin_short" THEN 33 ELSE 34

Decel ==
    /\ speedMs = 20
    /\ speedMs' = 10
    /\ distM' = IF MUTANT = "m5_stopping_margin_short" THEN 8 ELSE 9
    /\ UNCHANGED decelMs2

Stop ==
    /\ speedMs = 10
    /\ speedMs' = 0
    /\ distM' = 1
    /\ UNCHANGED decelMs2

Next == Decel \/ Stop \/ (speedMs = 0 /\ UNCHANGED vars)

ExactStoppingDistanceQ ==
    distM >= (speedMs * speedMs) / (2 * decelMs2)

====
