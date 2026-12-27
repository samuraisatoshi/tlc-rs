---- MODULE OrbitalBoosterMission ----
EXTENDS Naturals, TLC

CONSTANTS Nodes, MUTANT

VARIABLES
    phase,
    tmr,
    propellant,
    imuDrift,
    lateralErr,
    ftsArmed,
    degradedTurn

vars == <<phase, tmr, propellant, imuDrift, lateralErr, ftsArmed, degradedTurn>>

Phases == {"pad", "ascent", "meco", "stage_sep", "boostback", "entry_burn", "landing_burn", "landed", "aborted"}
TmrStates == {"healthy", "degraded", "resetting"}

Perms == Permutations(Nodes)

HasQuorum == \E a, b \in Nodes : a # b /\ tmr[a] = "healthy" /\ tmr[b] = "healthy"

Init ==
    /\ phase = "pad"
    /\ tmr = [n \in Nodes |-> "healthy"]
    /\ propellant = 5
    /\ imuDrift = 0
    /\ lateralErr = 0
    /\ ftsArmed = FALSE
    /\ degradedTurn = 0

Liftoff ==
    /\ phase = "pad"
    /\ HasQuorum
    /\ phase' = "ascent"
    /\ ftsArmed' = TRUE
    /\ propellant' = propellant - 1
    /\ UNCHANGED <<tmr, imuDrift, lateralErr, degradedTurn>>

Meco ==
    /\ phase = "ascent"
    /\ propellant >= 3
    /\ phase' = "meco"
    /\ propellant' = propellant - 1
    /\ UNCHANGED <<tmr, imuDrift, lateralErr, ftsArmed, degradedTurn>>

StageSep ==
    /\ phase = "meco"
    /\ phase' = "stage_sep"
    /\ lateralErr' = IF imuDrift >= 2 THEN 2 ELSE 0
    /\ propellant' = propellant - 1
    /\ UNCHANGED <<tmr, imuDrift, ftsArmed, degradedTurn>>

Boostback ==
    /\ phase = "stage_sep"
    /\ HasQuorum
    /\ phase' = "boostback"
    /\ propellant' = propellant - 1
    /\ UNCHANGED <<tmr, imuDrift, lateralErr, ftsArmed, degradedTurn>>

EntryIgnite ==
    /\ phase = "boostback"
    /\ propellant >= 1
    /\ phase' = "entry_burn"
    /\ UNCHANGED <<tmr, propellant, imuDrift, lateralErr, ftsArmed, degradedTurn>>

LandingBurn ==
    /\ phase = "entry_burn"
    /\ phase' = "landing_burn"
    /\ propellant' = propellant - 1
    /\ lateralErr' = IF imuDrift >= 2 THEN 2 ELSE lateralErr
    /\ UNCHANGED <<tmr, imuDrift, ftsArmed, degradedTurn>>

Touchdown ==
    /\ phase = "landing_burn"
    /\ HasQuorum
    /\ imuDrift < 2
    /\ lateralErr < 2
    /\ phase' = "landed"
    /\ ftsArmed' = FALSE
    /\ UNCHANGED <<tmr, propellant, imuDrift, lateralErr, degradedTurn>>

AbortMission ==
    /\ phase \in {"ascent", "meco", "stage_sep", "boostback", "entry_burn", "landing_burn"}
    /\ (imuDrift >= 2 \/ ~HasQuorum)
    /\ phase' = "aborted"
    /\ ftsArmed' = IF MUTANT = "m3_unclosed_abort" THEN TRUE ELSE FALSE
    /\ UNCHANGED <<tmr, propellant, imuDrift, lateralErr, degradedTurn>>

ImuDegrade ==
    /\ phase \in {"ascent", "meco", "stage_sep", "boostback", "entry_burn"}
    /\ imuDrift < 2
    /\ imuDrift' = imuDrift + 1
    /\ UNCHANGED <<phase, tmr, propellant, lateralErr, ftsArmed, degradedTurn>>

MutantEarlyLateralBreach ==
    /\ MUTANT = "m1_early_lateral_breach"
    /\ phase = "ascent"
    /\ imuDrift = 0
    /\ lateralErr = 0
    /\ lateralErr' = 2
    /\ UNCHANGED <<phase, tmr, propellant, imuDrift, ftsArmed, degradedTurn>>

TmrFault(n) ==
    /\ phase \notin {"landed", "aborted"}
    /\ tmr[n] = "healthy"
    /\ degradedTurn < 2
    /\ tmr' = [tmr EXCEPT ![n] = "degraded"]
    /\ degradedTurn' = degradedTurn + 1
    /\ UNCHANGED <<phase, propellant, imuDrift, lateralErr, ftsArmed>>

TmrReset(n) ==
    /\ tmr[n] = "degraded"
    /\ IF MUTANT = "m2_tmr_starvation"
       THEN \E m \in Nodes : m # n /\ tmr[m] = "degraded"
       ELSE TRUE
    /\ tmr' = [tmr EXCEPT ![n] = "resetting"]
    /\ UNCHANGED <<phase, propellant, imuDrift, lateralErr, ftsArmed, degradedTurn>>

TmrRestore(n) ==
    /\ tmr[n] = "resetting"
    /\ tmr' = [tmr EXCEPT ![n] = "healthy"]
    /\ UNCHANGED <<phase, propellant, imuDrift, lateralErr, ftsArmed, degradedTurn>>

PostLandingIdle ==
    /\ phase \in {"landed", "aborted"}
    /\ UNCHANGED vars

MutantPostLandingReignite ==
    /\ MUTANT = "m4_post_landing_reignite"
    /\ phase = "landed"
    /\ ftsArmed = FALSE
    /\ ftsArmed' = TRUE
    /\ UNCHANGED <<phase, tmr, propellant, imuDrift, lateralErr, degradedTurn>>

AdvancePhase ==
    Liftoff \/ Meco \/ StageSep \/ Boostback \/ EntryIgnite \/ LandingBurn \/ Touchdown \/ AbortMission

TmrStep ==
    \E n \in Nodes : TmrFault(n) \/ TmrReset(n) \/ TmrRestore(n)

Next ==
    \/ AdvancePhase
    \/ ImuDegrade
    \/ TmrStep
    \/ PostLandingIdle
    \/ MutantEarlyLateralBreach
    \/ MutantPostLandingReignite

Spec ==
    /\ Init
    /\ [][Next]_vars
    /\ WF_vars(AdvancePhase)
    /\ \A n \in Nodes : WF_vars(TmrReset(n)) /\ WF_vars(TmrRestore(n))

SpecClosure ==
    /\ Spec
    /\ [](phase = "aborted" => <>~ftsArmed)

TypeOK ==
    /\ phase \in Phases
    /\ tmr \in [Nodes -> TmrStates]
    /\ propellant \in 0..5
    /\ imuDrift \in 0..2
    /\ lateralErr \in 0..2
    /\ ftsArmed \in BOOLEAN
    /\ degradedTurn \in 0..2

SafeLandedFts ==
    phase = "landed" => ~ftsArmed

TelemetryContract ==
    ~<>(imuDrift >= 2) -+-> ~<>(lateralErr >= 2)

TmrRecoveryLiveness ==
    \A n \in Nodes : [](tmr[n] = "degraded" => <>(tmr[n] = "healthy"))

MissionTermination ==
    <>(phase \in {"landed", "aborted"})

PostLandLock ==
    (phase = "pad") => [][~MutantPostLandingReignite]_vars

SafeAbortMilestone ==
    <><<Liftoff>>_vars

====
