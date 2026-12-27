---- MODULE FsdAebController ----
EXTENDS Naturals, TLC

CONSTANTS Sensors, MUTANT

VARIABLES
    mode,
    sensorHealth,
    speed,
    gap,
    perceptionLag,
    aebActive,
    brakeLock,
    faultBudget

vars == <<mode, sensorHealth, speed, gap, perceptionLag, aebActive, brakeLock, faultBudget>>

Modes == {"cruise", "follow", "aeb_braking", "mrm_pullover", "stopped", "collision"}
HealthStates == {"ok", "occluded", "calibrating"}

Perms == Permutations(Sensors)

HasQuorum == \E a, b \in Sensors : a # b /\ sensorHealth[a] = "ok" /\ sensorHealth[b] = "ok"

Init ==
    /\ mode = "cruise"
    /\ sensorHealth = [s \in Sensors |-> "ok"]
    /\ speed = 2
    /\ gap = 6
    /\ perceptionLag = 0
    /\ aebActive = FALSE
    /\ brakeLock = FALSE
    /\ faultBudget = 0

DetectObstacle ==
    /\ mode = "cruise"
    /\ mode' = "follow"
    /\ gap' = 4
    /\ UNCHANGED <<sensorHealth, speed, perceptionLag, aebActive, brakeLock, faultBudget>>

EngageAeb ==
    /\ mode = "follow"
    /\ HasQuorum
    /\ perceptionLag < 2
    /\ mode' = "aeb_braking"
    /\ aebActive' = TRUE
    /\ speed' = IF speed > 1 THEN speed - 1 ELSE 1
    /\ gap' = IF gap > 1 THEN gap - 1 ELSE 1
    /\ UNCHANGED <<sensorHealth, perceptionLag, brakeLock, faultBudget>>

DecelToStop ==
    /\ mode = "aeb_braking"
    /\ speed > 0
    /\ speed' = speed - 1
    /\ mode' = IF speed = 1 THEN "stopped" ELSE "aeb_braking"
    /\ brakeLock' = IF speed = 1 THEN TRUE ELSE FALSE
    /\ UNCHANGED <<sensorHealth, gap, perceptionLag, aebActive, faultBudget>>

TriggerMrm ==
    /\ mode \in {"cruise", "follow", "aeb_braking"}
    /\ (perceptionLag >= 2 \/ ~HasQuorum)
    /\ mode' = "mrm_pullover"
    /\ aebActive' = TRUE
    /\ speed' = 0
    /\ brakeLock' = IF MUTANT = "m3_unclosed_mrm" THEN FALSE ELSE TRUE
    /\ UNCHANGED <<sensorHealth, gap, perceptionLag, faultBudget>>

CompleteMrm ==
    /\ mode = "mrm_pullover"
    /\ brakeLock = TRUE
    /\ mode' = "stopped"
    /\ UNCHANGED <<sensorHealth, speed, gap, perceptionLag, aebActive, brakeLock, faultBudget>>

LagDegrade ==
    /\ mode \in {"cruise", "follow", "aeb_braking"}
    /\ perceptionLag < 2
    /\ perceptionLag' = perceptionLag + 1
    /\ UNCHANGED <<mode, sensorHealth, speed, gap, aebActive, brakeLock, faultBudget>>

LateCrashAfterLag ==
    /\ mode = "mrm_pullover"
    /\ perceptionLag >= 2
    /\ MUTANT = "none"
    /\ FALSE

MutantLateAebCollision ==
    /\ MUTANT = "m1_aeb_late_brake"
    /\ mode = "follow"
    /\ perceptionLag = 0
    /\ mode' = "collision"
    /\ gap' = 0
    /\ UNCHANGED <<sensorHealth, speed, perceptionLag, aebActive, brakeLock, faultBudget>>

SensorOcclude(s) ==
    /\ mode \notin {"stopped", "collision"}
    /\ sensorHealth[s] = "ok"
    /\ faultBudget < 3
    /\ sensorHealth' = [sensorHealth EXCEPT ![s] = "occluded"]
    /\ faultBudget' = faultBudget + 1
    /\ UNCHANGED <<mode, speed, gap, perceptionLag, aebActive, brakeLock>>

SensorCalibrate(s) ==
    /\ sensorHealth[s] = "occluded"
    /\ IF MUTANT = "m2_sensor_starvation"
       THEN \E t \in Sensors : t # s /\ sensorHealth[t] = "occluded"
       ELSE TRUE
    /\ sensorHealth' = [sensorHealth EXCEPT ![s] = "calibrating"]
    /\ UNCHANGED <<mode, speed, gap, perceptionLag, aebActive, brakeLock, faultBudget>>

SensorRestore(s) ==
    /\ sensorHealth[s] = "calibrating"
    /\ sensorHealth' = [sensorHealth EXCEPT ![s] = "ok"]
    /\ UNCHANGED <<mode, speed, gap, perceptionLag, aebActive, brakeLock, faultBudget>>

MutantUnintendedAccel ==
    /\ MUTANT = "m4_unintended_accel"
    /\ mode = "stopped"
    /\ brakeLock = TRUE
    /\ speed' = 1
    /\ brakeLock' = FALSE
    /\ UNCHANGED <<mode, sensorHealth, gap, perceptionLag, aebActive, faultBudget>>

StoppedIdle ==
    /\ mode \in {"stopped", "collision"}
    /\ UNCHANGED vars

ControlStep ==
    DetectObstacle \/ EngageAeb \/ DecelToStop \/ TriggerMrm \/ CompleteMrm

SensorStep ==
    \E s \in Sensors : SensorOcclude(s) \/ SensorCalibrate(s) \/ SensorRestore(s)

Next ==
    \/ ControlStep
    \/ LagDegrade
    \/ SensorStep
    \/ StoppedIdle
    \/ MutantLateAebCollision
    \/ MutantUnintendedAccel

Spec ==
    /\ Init
    /\ [][Next]_vars
    /\ WF_vars(ControlStep)
    /\ \A s \in Sensors : WF_vars(SensorCalibrate(s)) /\ WF_vars(SensorRestore(s))

SpecClosure ==
    /\ Spec
    /\ [](mode = "mrm_pullover" => <>(mode = "stopped" /\ brakeLock))

TypeOK ==
    /\ mode \in Modes
    /\ sensorHealth \in [Sensors -> HealthStates]
    /\ speed \in 0..2
    /\ gap \in 0..6
    /\ perceptionLag \in 0..2
    /\ aebActive \in BOOLEAN
    /\ brakeLock \in BOOLEAN
    /\ faultBudget \in 0..3

StoppedZeroSpeed ==
    (mode = "stopped" /\ brakeLock) => speed = 0

PerceptionSafetyContract ==
    ~<>(perceptionLag >= 2) -+-> ~<>(mode = "collision")

SensorRecoveryLiveness ==
    \A s \in Sensors : [](sensorHealth[s] = "occluded" => <>(sensorHealth[s] = "ok"))

SafeStopLiveness ==
    <>(mode = "stopped")

PostStopHoldLock ==
    (mode = "cruise") => [][~MutantUnintendedAccel]_vars

DetectMilestone ==
    <><<DetectObstacle \/ TriggerMrm>>_vars

====
