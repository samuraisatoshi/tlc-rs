---- MODULE ExactOrbitalFuelSplit ----
EXTENDS Reals

VARIABLES step, totalMass, stage1, stage2, reserve
vars == <<step, totalMass, stage1, stage2, reserve>>

Init ==
    /\ step = 0
    /\ totalMass = 1000
    /\ stage1 = totalMass * (1 / 2)
    /\ stage2 = totalMass * (1 / 3)
    /\ reserve = totalMass * (1 / 6)

ScaleUp ==
    /\ step < 4
    /\ step' = step + 1
    /\ totalMass' = totalMass * totalMass
    /\ stage1' = (totalMass * totalMass) * (1 / 2)
    /\ stage2' = (totalMass * totalMass) * (1 / 3)
    /\ reserve' = (totalMass * totalMass) * (1 / 6)

Hold ==
    /\ step = 4
    /\ UNCHANGED vars

Next == ScaleUp \/ Hold

ConservationInv == stage1 + stage2 + reserve = totalMass
FractionIdentity == (1 / 3) + (1 / 6) = 1 / 2
LeakBugInv == (stage1 + stage2) = totalMass
====
