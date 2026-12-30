---- MODULE UnifiedLetActionIrReorder ----
EXTENDS Naturals

CONSTANTS BUG_LET_PREFIX_SKIPS_REORDER, BUG_ACTION_IR_STALE_PRIMED_REG, BUG_FA_POISONS_LET_PLAN

VARIABLES phase, extMode, letPrefixGt0, outOfOrderPrime, hasUnknownOp,
          actionIrHasUnassignedPrime, letFastPathRan, reorderRan, actionIrRan, usedStalePrimedReg

Init ==
    /\ phase = 0
    /\ extMode = FALSE
    /\ letPrefixGt0 = FALSE
    /\ outOfOrderPrime = FALSE
    /\ hasUnknownOp = FALSE
    /\ actionIrHasUnassignedPrime = FALSE
    /\ letFastPathRan = FALSE
    /\ reorderRan = FALSE
    /\ actionIrRan = FALSE
    /\ usedStalePrimedReg = FALSE

Evaluate(em, lp, ooo, unk, stale) ==
    /\ phase = 0
    /\ phase' = 1
    /\ extMode' = em
    /\ letPrefixGt0' = lp
    /\ outOfOrderPrime' = ooo
    /\ hasUnknownOp' = unk
    /\ actionIrHasUnassignedPrime' = stale
    /\ LET runActionIr == ~stale \/ BUG_ACTION_IR_STALE_PRIMED_REG
           staleReg == stale /\ BUG_ACTION_IR_STALE_PRIMED_REG
           poisoned == unk /\ BUG_FA_POISONS_LET_PLAN
           blocksLet == em /\ (ooo \/ poisoned)
           runLetFast == ~runActionIr /\ lp /\ (~blocksLet \/ BUG_LET_PREFIX_SKIPS_REORDER)
           runReorder == ~runActionIr /\ em /\ ooo /\ ~runLetFast
       IN /\ letFastPathRan' = runLetFast
          /\ reorderRan' = runReorder
          /\ actionIrRan' = runActionIr
          /\ usedStalePrimedReg' = staleReg

Next ==
    \E em, lp, ooo, unk, stale \in BOOLEAN : Evaluate(em, lp, ooo, unk, stale)

InvLetPrefixDoesNotBypassReorder ==
    (phase = 1 /\ extMode /\ outOfOrderPrime) => ~letFastPathRan

InvInOrderFaKeepsLetFastPath ==
    (phase = 1 /\ extMode /\ letPrefixGt0 /\ ~outOfOrderPrime /\ hasUnknownOp /\ actionIrHasUnassignedPrime)
        => letFastPathRan

InvActionIrNeverReadsUnassignedPrime ==
    (phase = 1 /\ actionIrHasUnassignedPrime) => (~actionIrRan /\ ~usedStalePrimedReg)
====
