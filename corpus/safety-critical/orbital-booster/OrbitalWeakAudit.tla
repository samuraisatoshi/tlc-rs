---- MODULE OrbitalWeakAudit ----
EXTENDS Naturals

VARIABLES stage, rcsTemp

Init == stage = 0 /\ rcsTemp = 20
Next == stage' = stage /\ rcsTemp' = rcsTemp
Safety == TRUE

====
