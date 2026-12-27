---- MODULE MissionAbstract ----
EXTENDS Integers
VARIABLE missionPhase
Init == missionPhase = 0
Next == missionPhase' = missionPhase
====
