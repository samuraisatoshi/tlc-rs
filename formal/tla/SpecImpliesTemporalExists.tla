---- MODULE SpecImpliesTemporalExists ----
EXTENDS Naturals

CONSTANTS BUG_ALLOW_NEG_OR_BOX, BUG_REJECT_SPEC_IMPLIES

Shapes == {"BareEE", "SpecImpliesEE", "OtherImpliesEE", "NegEE", "BoxEE", "DisjEE"}

VARIABLES phase, extMode, shape, accepted

Init ==
    /\ phase = 0
    /\ extMode = FALSE
    /\ shape = "BareEE"
    /\ accepted = FALSE

Check(em, sh) ==
    /\ phase = 0
    /\ phase' = 1
    /\ extMode' = em
    /\ shape' = sh
    /\ LET posOk ==
               sh = "BareEE"
               \/ (sh = "SpecImpliesEE" /\ ~BUG_REJECT_SPEC_IMPLIES)
               \/ (sh \in {"NegEE", "BoxEE", "DisjEE"} /\ BUG_ALLOW_NEG_OR_BOX)
       IN accepted' = (em /\ posOk)

Next ==
    \E em \in BOOLEAN, sh \in Shapes : Check(em, sh)

InvClassicRejectsAllEE ==
    (phase = 1 /\ ~extMode) => ~accepted

InvExactPositiveAcceptance ==
    (phase = 1 /\ extMode) =>
        (accepted <=> (shape \in {"BareEE", "SpecImpliesEE"}))
====
