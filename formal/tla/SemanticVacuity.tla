---- MODULE SemanticVacuity ----
EXTENDS Naturals

CONSTANTS BugAllowPartial, BugStrictClaimsProof

VARIABLES mode, complete, unwitnessed, emitted, exitCode, proofClaimed

vars == <<mode, complete, unwitnessed, emitted, exitCode, proofClaimed>>

Modes == {"off", "warn", "strict"}

ShouldEmit(m, c, u) ==
    /\ m # "off"
    /\ u
    /\ IF BugAllowPartial THEN TRUE ELSE c

ExitFor(m, e) ==
    IF e /\ m = "strict" THEN 5 ELSE 0

ProofFor(m, e) ==
    IF e /\ m = "strict" THEN BugStrictClaimsProof ELSE (m # "strict" \/ ~e)

Init ==
    /\ mode \in Modes
    /\ complete \in BOOLEAN
    /\ unwitnessed \in BOOLEAN
    /\ LET e == ShouldEmit(mode, complete, unwitnessed)
       IN /\ emitted = e
          /\ exitCode = ExitFor(mode, e)
          /\ proofClaimed = ProofFor(mode, e)

Next == UNCHANGED vars

NoFalseVacuityOnPartial ==
    (~complete \/ mode = "off") => ~emitted

StrictBlocksProof ==
    (emitted /\ mode = "strict") => (exitCode = 5 /\ ~proofClaimed)

WarnKeepsZeroExit ==
    (emitted /\ mode = "warn") => exitCode = 0
====
