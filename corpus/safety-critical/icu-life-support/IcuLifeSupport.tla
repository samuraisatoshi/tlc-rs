---- MODULE IcuLifeSupport ----
EXTENDS Naturals, TLC

CONSTANTS Monitors, MUTANT

VARIABLES
    ventMode,
    monitors,
    powerSource,
    o2Level,
    peepOk,
    pumpInterlock,
    alarmAck,
    faultBudget

vars == <<ventMode, monitors, powerSource, o2Level, peepOk, pumpInterlock, alarmAck, faultBudget>>

VentModes == {"assist_control", "apnea_detected", "backup_vent", "stabilized", "hypoxia"}
MonitorStates == {"online", "detached", "recalibrating"}
PowerStates == {"mains", "battery", "depleted"}

Perms == Permutations(Monitors)

HasMonitorQuorum ==
    \E a, b \in Monitors : a # b /\ monitors[a] = "online" /\ monitors[b] = "online"

Init ==
    /\ ventMode = "assist_control"
    /\ monitors = [m \in Monitors |-> "online"]
    /\ powerSource = "mains"
    /\ o2Level = 3
    /\ peepOk = TRUE
    /\ pumpInterlock = TRUE
    /\ alarmAck = FALSE
    /\ faultBudget = 0

DetectApnea ==
    /\ ventMode = "assist_control"
    /\ ventMode' = "apnea_detected"
    /\ o2Level' = 2
    /\ UNCHANGED <<monitors, powerSource, peepOk, pumpInterlock, alarmAck, faultBudget>>

AckAlarm ==
    /\ ventMode \in {"apnea_detected", "backup_vent"}
    /\ ~alarmAck
    /\ alarmAck' = TRUE
    /\ UNCHANGED <<ventMode, monitors, powerSource, o2Level, peepOk, pumpInterlock, faultBudget>>

EngageBackupVent ==
    /\ ventMode = "apnea_detected"
    /\ HasMonitorQuorum
    /\ powerSource # "depleted"
    /\ ventMode' = "backup_vent"
    /\ peepOk' = IF MUTANT = "m3_unclosed_apnea" THEN FALSE ELSE TRUE
    /\ o2Level' = IF o2Level > 1 THEN o2Level - 1 ELSE 1
    /\ UNCHANGED <<monitors, powerSource, pumpInterlock, alarmAck, faultBudget>>

BatteryEmergencyBackup ==
    /\ ventMode \in {"assist_control", "apnea_detected"}
    /\ (powerSource = "depleted" \/ ~HasMonitorQuorum)
    /\ ventMode' = "backup_vent"
    /\ peepOk' = IF MUTANT = "m3_unclosed_apnea" THEN FALSE ELSE TRUE
    /\ o2Level' = 2
    /\ UNCHANGED <<monitors, powerSource, pumpInterlock, alarmAck, faultBudget>>

StabilizePatient ==
    /\ ventMode = "backup_vent"
    /\ peepOk = TRUE
    /\ ventMode' = "stabilized"
    /\ o2Level' = 3
    /\ UNCHANGED <<monitors, powerSource, peepOk, pumpInterlock, alarmAck, faultBudget>>

PowerDegrade ==
    /\ ventMode \in {"assist_control", "apnea_detected", "backup_vent"}
    /\ powerSource \in {"mains", "battery"}
    /\ powerSource' = IF powerSource = "mains" THEN "battery" ELSE "depleted"
    /\ UNCHANGED <<ventMode, monitors, o2Level, peepOk, pumpInterlock, alarmAck, faultBudget>>

MonitorDetach(m) ==
    /\ ventMode \notin {"stabilized", "hypoxia"}
    /\ monitors[m] = "online"
    /\ faultBudget < 3
    /\ monitors' = [monitors EXCEPT ![m] = "detached"]
    /\ faultBudget' = faultBudget + 1
    /\ UNCHANGED <<ventMode, powerSource, o2Level, peepOk, pumpInterlock, alarmAck>>

MonitorRecalibrate(m) ==
    /\ monitors[m] = "detached"
    /\ IF MUTANT = "m2_monitor_starvation"
       THEN \E t \in Monitors : t # m /\ monitors[t] = "detached"
       ELSE TRUE
    /\ monitors' = [monitors EXCEPT ![m] = "recalibrating"]
    /\ UNCHANGED <<ventMode, powerSource, o2Level, peepOk, pumpInterlock, alarmAck, faultBudget>>

MonitorRestore(m) ==
    /\ monitors[m] = "recalibrating"
    /\ monitors' = [monitors EXCEPT ![m] = "online"]
    /\ UNCHANGED <<ventMode, powerSource, o2Level, peepOk, pumpInterlock, alarmAck, faultBudget>>

MutantEarlyHypoxia ==
    /\ MUTANT = "m1_hypoxia_before_power_loss"
    /\ ventMode = "apnea_detected"
    /\ powerSource = "mains"
    /\ ventMode' = "hypoxia"
    /\ o2Level' = 0
    /\ UNCHANGED <<monitors, powerSource, peepOk, pumpInterlock, alarmAck, faultBudget>>

MutantPumpOverdoseUnlock ==
    /\ MUTANT = "m4_pump_interlock_bypass"
    /\ ventMode = "stabilized"
    /\ pumpInterlock = TRUE
    /\ pumpInterlock' = FALSE
    /\ o2Level' = 1
    /\ UNCHANGED <<ventMode, monitors, powerSource, peepOk, alarmAck, faultBudget>>

StableIdle ==
    /\ ventMode \in {"stabilized", "hypoxia"}
    /\ UNCHANGED vars

ClinicalStep ==
    DetectApnea \/ EngageBackupVent \/ BatteryEmergencyBackup \/ StabilizePatient

MonitorStep ==
    \E m \in Monitors : MonitorDetach(m) \/ MonitorRecalibrate(m) \/ MonitorRestore(m)

Next ==
    \/ ClinicalStep
    \/ AckAlarm
    \/ PowerDegrade
    \/ MonitorStep
    \/ StableIdle
    \/ MutantEarlyHypoxia
    \/ MutantPumpOverdoseUnlock

Spec ==
    /\ Init
    /\ [][Next]_vars
    /\ WF_vars(ClinicalStep)
    /\ \A m \in Monitors : WF_vars(MonitorRecalibrate(m)) /\ WF_vars(MonitorRestore(m))

SpecClosure ==
    /\ Spec
    /\ [](ventMode = "backup_vent" => <>(ventMode = "stabilized" /\ peepOk))

TypeOK ==
    /\ ventMode \in VentModes
    /\ monitors \in [Monitors -> MonitorStates]
    /\ powerSource \in PowerStates
    /\ o2Level \in 0..3
    /\ peepOk \in BOOLEAN
    /\ pumpInterlock \in BOOLEAN
    /\ alarmAck \in BOOLEAN
    /\ faultBudget \in 0..3

SafeStabilizedInv ==
    (ventMode = "stabilized" /\ pumpInterlock) => (peepOk /\ o2Level >= 2)

PowerVentContract ==
    ~<>(powerSource = "depleted") -+-> ~<>(ventMode = "hypoxia")

MonitorRecoveryLiveness ==
    \A m \in Monitors : [](monitors[m] = "detached" => <>(monitors[m] = "online"))

PatientRecoveryLiveness ==
    <>(ventMode = "stabilized")

PostStabilizePumpLock ==
    (ventMode = "assist_control") => [][~MutantPumpOverdoseUnlock]_vars

ApneaResponseMilestone ==
    <><<DetectApnea \/ BatteryEmergencyBackup>>_vars

====
