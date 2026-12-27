---- MODULE IcuWeakAudit ----
EXTENDS Naturals

VARIABLES ventRate, spo2Sensor

Init == ventRate = 12 /\ spo2Sensor = 98
Next == ventRate' = ventRate /\ spo2Sensor' = spo2Sensor
Safety == TRUE

====
