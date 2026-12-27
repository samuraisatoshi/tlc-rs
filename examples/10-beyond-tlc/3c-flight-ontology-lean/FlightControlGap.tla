---- MODULE FlightControlGap ----
VARIABLES phase, rawSensorDrift
Init == phase = 0 /\ rawSensorDrift = 0
Next == phase' = phase /\ rawSensorDrift' = rawSensorDrift
====
