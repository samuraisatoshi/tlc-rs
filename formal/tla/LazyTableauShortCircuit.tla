---- MODULE LazyTableauShortCircuit ----
EXTENDS Naturals

CONSTANTS BUG_EAGER_LEAF, BUG_EVAL_INACTIVE_SOL

VARIABLES phase, initConsistent, lhsHolds, rhsPartial,
          rhsEvaluated, partialCrash

Init ==
    /\ phase = 0
    /\ initConsistent = FALSE
    /\ lhsHolds = FALSE
    /\ rhsPartial = FALSE
    /\ rhsEvaluated = FALSE
    /\ partialCrash = FALSE

Step(initOk, lhs, partial) ==
    /\ phase = 0
    /\ phase' = 1
    /\ initConsistent' = initOk
    /\ lhsHolds' = lhs
    /\ rhsPartial' = partial
    /\ LET solActive == initOk \/ BUG_EVAL_INACTIVE_SOL
           evalRhs == solActive /\ (lhs \/ BUG_EAGER_LEAF)
           crash == evalRhs /\ partial
       IN /\ rhsEvaluated' = evalRhs
          /\ partialCrash' = crash

Next ==
    \E initOk, lhs, partial \in BOOLEAN : Step(initOk, lhs, partial)

InvNoEvalAfterFalseLhs ==
    (phase = 1 /\ ~lhsHolds) => ~rhsEvaluated

InvNoEvalOnInactiveSolution ==
    (phase = 1 /\ ~initConsistent) => ~rhsEvaluated

InvNoSpuriousCrash ==
    (phase = 1 /\ (~initConsistent \/ ~lhsHolds)) => ~partialCrash

InvSoundWhenReachable ==
    (phase = 1 /\ initConsistent /\ lhsHolds) => rhsEvaluated
====
