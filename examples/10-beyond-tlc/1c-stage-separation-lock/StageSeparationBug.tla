---- MODULE StageSeparationBug ----
EXTENDS Naturals

VARIABLES phase, stageAttached, valvesOpen, safeMode
vars == <<phase, stageAttached, valvesOpen, safeMode>>

Init ==
    /\ phase = "ascent"
    /\ stageAttached = TRUE
    /\ valvesOpen = TRUE
    /\ safeMode = FALSE

StageSep ==
    /\ phase = "ascent"
    /\ stageAttached = TRUE
    /\ phase' = "boostback"
    /\ stageAttached' = FALSE
    /\ valvesOpen' = TRUE
    /\ safeMode' = FALSE

EntryBurn ==
    /\ phase = "boostback"
    /\ phase' = "entry"
    /\ UNCHANGED <<stageAttached, valvesOpen, safeMode>>

LandingTouchdown ==
    /\ phase = "entry"
    /\ phase' = "landed"
    /\ stageAttached' = FALSE
    /\ valvesOpen' = FALSE
    /\ safeMode' = TRUE

TelemetryOnly ==
    /\ phase = "landed"
    /\ safeMode = TRUE
    /\ valvesOpen = FALSE
    /\ UNCHANGED vars

UncommandedValveVent ==
    /\ phase = "landed"
    /\ safeMode = TRUE
    /\ valvesOpen = FALSE
    /\ valvesOpen' = TRUE
    /\ UNCHANGED <<phase, stageAttached, safeMode>>

Next == StageSep \/ EntryBurn \/ LandingTouchdown \/ TelemetryOnly \/ UncommandedValveVent

Spec ==
    /\ Init
    /\ [][Next]_vars
    /\ WF_vars(StageSep)
    /\ WF_vars(EntryBurn)
    /\ WF_vars(LandingTouchdown)

AllowedStep == StageSep \/ EntryBurn \/ LandingTouchdown \/ TelemetryOnly
SepMilestone == <><<StageSep>>_vars
SafeLock == (phase = "ascent") => [][AllowedStep]_vars
====
