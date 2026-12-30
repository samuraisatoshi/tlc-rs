---- MODULE RealsModuleAndDecimal ----
EXTENDS Naturals

CONSTANTS BUG_LEAK_EXT_INT, BUG_CLASSIC_ACCEPT_DEC

VARIABLES phase, extMode, hasRealsModule, hasDecimal, hasIntOverflow,
          decimalAccepted, overflowDetected

Init ==
    /\ phase = 0
    /\ extMode = FALSE
    /\ hasRealsModule = FALSE
    /\ hasDecimal = FALSE
    /\ hasIntOverflow = FALSE
    /\ decimalAccepted = FALSE
    /\ overflowDetected = FALSE

Evaluate(em, reals, dec, ovf) ==
    /\ phase = 0
    /\ phase' = 1
    /\ extMode' = em
    /\ hasRealsModule' = reals
    /\ hasDecimal' = dec
    /\ hasIntOverflow' = ovf
    /\ LET useExtRealsOps == em /\ (reals \/ BUG_LEAK_EXT_INT)
           acceptDec == dec /\ (em \/ BUG_CLASSIC_ACCEPT_DEC)
           ovfErr == ovf /\ ~useExtRealsOps
       IN /\ decimalAccepted' = acceptDec
          /\ overflowDetected' = ovfErr

Next ==
    \E em, reals, dec, ovf \in BOOLEAN : Evaluate(em, reals, dec, ovf)

InvClassicRejectsDecimal ==
    (phase = 1 /\ ~extMode /\ hasDecimal) => ~decimalAccepted

InvDefaultAcceptsDecimal ==
    (phase = 1 /\ extMode /\ hasDecimal) => decimalAccepted

InvIntOverflowParityWithoutReals ==
    (phase = 1 /\ ~hasRealsModule /\ hasIntOverflow) => overflowDetected

InvRealsPromotesOverflow ==
    (phase = 1 /\ extMode /\ hasRealsModule /\ hasIntOverflow) => ~overflowDetected
====
