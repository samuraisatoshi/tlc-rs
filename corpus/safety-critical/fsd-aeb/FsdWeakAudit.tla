---- MODULE FsdWeakAudit ----
EXTENDS Naturals

VARIABLES speed, lidarTemp

Init == speed = 0 /\ lidarTemp = 25
Next == speed' = speed /\ lidarTemp' = lidarTemp
Safety == TRUE

====
