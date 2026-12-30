---- MODULE ParallelSymLivenessCommit ----
EXTENDS Naturals

CONSTANTS BUG_PARTIAL_RAW_STEPS_ON_STOP, BUG_UNBOUNDED_RAW_STEPS

VARIABLES phase, stopped, rawSteps, capHit, ranAqg, unsoundVerdict

Init ==
    /\ phase = 0
    /\ stopped = FALSE
    /\ rawSteps = 0
    /\ capHit = FALSE
    /\ ranAqg = FALSE
    /\ unsoundVerdict = FALSE

CommitBatch ==
    /\ phase = 0
    /\ rawSteps < 3
    /\ rawSteps' = rawSteps + 1
    /\ capHit' = IF ~BUG_UNBOUNDED_RAW_STEPS /\ rawSteps + 1 >= 3 THEN TRUE ELSE capHit
    /\ UNCHANGED <<phase, stopped, ranAqg, unsoundVerdict>>

TripStop ==
    /\ phase = 0
    /\ ~stopped
    /\ stopped' = TRUE
    /\ UNCHANGED <<phase, rawSteps, capHit, ranAqg, unsoundVerdict>>

Finish ==
    /\ phase = 0
    /\ phase' = 1
    /\ UNCHANGED <<stopped, rawSteps, capHit>>
    /\ LET canRun == ~stopped /\ ~capHit
           doRun == canRun \/ (stopped /\ BUG_PARTIAL_RAW_STEPS_ON_STOP)
       IN /\ ranAqg' = doRun
          /\ unsoundVerdict' = (doRun /\ (stopped \/ capHit))

Next ==
    \/ CommitBatch
    \/ TripStop
    \/ Finish

InvNoAqgOnPartial ==
    (phase = 1 /\ stopped) => ~ranAqg

InvRawStepsCapped ==
    (rawSteps = 3) => capHit

InvNoUnsoundVerdict ==
    ~unsoundVerdict
====
