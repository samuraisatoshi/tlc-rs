---- MODULE DroneshipContract ----
EXTENDS Naturals

MaxDrift  == 2
PadRadius == 3

VARIABLES phase, imuDrift, lateralErr
vars == <<phase, imuDrift, lateralErr>>

Init ==
    /\ phase = "descent"
    /\ imuDrift = 0
    /\ lateralErr = 0

NominalCorrection ==
    /\ phase = "descent"
    /\ imuDrift < MaxDrift
    /\ imuDrift' = imuDrift + 1
    /\ lateralErr' = lateralErr + 1
    /\ UNCHANGED phase

SensorDegrade ==
    /\ phase = "descent"
    /\ imuDrift = MaxDrift
    /\ imuDrift' = MaxDrift + 2
    /\ UNCHANGED lateralErr
    /\ phase' = "degraded"

LateralExcursion ==
    /\ phase = "degraded"
    /\ lateralErr' = PadRadius + 2
    /\ UNCHANGED imuDrift
    /\ phase' = "divert"

Hold ==
    /\ phase = "divert"
    /\ UNCHANGED vars

Next == NominalCorrection \/ SensorDegrade \/ LateralExcursion \/ Hold

ContractOk  == [](imuDrift <= MaxDrift) -+-> [](lateralErr <= PadRadius)
ContractBug == [](imuDrift <= MaxDrift) -+-> [](lateralErr < PadRadius - 1)
====
