---- MODULE BoosterPropellantOk ----
EXTENDS Integers

ReserveLox == 15
ReserveCh4 == 10

VARIABLES phase, lox, ch4, altitude
vars == <<phase, lox, ch4, altitude>>

Init ==
    /\ phase = "pad"
    /\ lox = 100
    /\ ch4 = 75
    /\ altitude = 0

Ascent ==
    /\ phase = "pad"
    /\ phase' = "ascent"
    /\ lox' >= ReserveLox
    /\ ch4' >= ReserveCh4
    /\ lox' = lox - 40
    /\ ch4' = ch4 - 30
    /\ altitude' = 70

Meco ==
    /\ phase = "ascent"
    /\ phase' = "meco"
    /\ lox' >= ReserveLox
    /\ ch4' >= ReserveCh4
    /\ lox' = lox - 15
    /\ ch4' = ch4 - 10
    /\ altitude' = 110

Boostback ==
    /\ phase = "meco"
    /\ phase' = "boostback"
    /\ lox' >= ReserveLox
    /\ ch4' >= ReserveCh4
    /\ lox' = lox - 15
    /\ ch4' = ch4 - 10
    /\ altitude' = 85

EntryBurn ==
    /\ phase = "boostback"
    /\ phase' = "entry"
    /\ lox' >= ReserveLox
    /\ ch4' >= ReserveCh4
    /\ lox' = lox - 10
    /\ ch4' = ch4 - 8
    /\ altitude' = 25

LandingBurn ==
    /\ phase = "entry"
    /\ phase' = "landed"
    /\ lox' >= ReserveLox
    /\ ch4' >= ReserveCh4
    /\ lox' = lox - 5
    /\ ch4' = ch4 - 5
    /\ altitude' = 0

Hold ==
    /\ phase = "landed"
    /\ UNCHANGED vars

Next == Ascent \/ Meco \/ Boostback \/ EntryBurn \/ LandingBurn \/ Hold

ReserveInv == lox >= ReserveLox /\ ch4 >= ReserveCh4
TypeOK ==
    /\ phase \in {"pad", "ascent", "meco", "boostback", "entry", "landed"}
    /\ lox \in 0..100
    /\ ch4 \in 0..75
    /\ altitude \in 0..110
====
