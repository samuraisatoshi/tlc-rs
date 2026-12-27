---- MODULE AtomicBurnSequence ----
EXTENDS Integers

VARIABLES engineState, chamberTemp, thrust
vars == <<engineState, chamberTemp, thrust>>

Init ==
    /\ engineState = "standby"
    /\ chamberTemp = 20
    /\ thrust = 0

PreChill ==
    /\ engineState = "standby"
    /\ chamberTemp' = -180
    /\ engineState' = "chilled"
    /\ thrust' = 0

MainIgnite ==
    /\ engineState = "chilled"
    /\ chamberTemp <= -150
    /\ engineState' = "firing"
    /\ thrust' = 100
    /\ UNCHANGED chamberTemp

HotIgniteBug ==
    /\ engineState = "standby"
    /\ chamberTemp > -150
    /\ engineState' = "firing"
    /\ thrust' = 100
    /\ UNCHANGED chamberTemp

Cutoff ==
    /\ engineState = "firing"
    /\ engineState' = "landed"
    /\ thrust' = 0
    /\ UNCHANGED chamberTemp

Hold ==
    /\ engineState = "landed"
    /\ UNCHANGED vars

NextOk  == (PreChill \cdot MainIgnite) \/ Cutoff \/ Hold
NextBug == (PreChill \cdot MainIgnite) \/ HotIgniteBug \/ Cutoff \/ Hold

ThermalSafety == (thrust > 0) => (chamberTemp <= -150)
TypeOK ==
    /\ engineState \in {"standby", "chilled", "firing", "landed"}
    /\ chamberTemp \in {-180, 20}
    /\ thrust \in {0, 100}
====
