---- MODULE FlightControlImpl ----
EXTENDS Integers
VARIABLE phase
Mission == INSTANCE MissionAbstract WITH missionPhase <- phase
Init == phase = 0
Next == phase' = 1 - phase
TypeOK == phase \in {0, 1}
====
