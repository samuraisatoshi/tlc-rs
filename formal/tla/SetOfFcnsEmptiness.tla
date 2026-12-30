---- MODULE SetOfFcnsEmptiness ----
EXTENDS Naturals

CONSTANTS BUG_EQ_SHORTCUT, BUG_INF_EMPTY_RANGE

Kinds == {"Empty", "FinA", "FinB", "Inf"}

VARIABLES phase, d1, r1, d2, r2,
          isEmpty1, isFinite1, isEnum1, eqResult

Init ==
    /\ phase = 0
    /\ d1 = "Empty"
    /\ r1 = "Empty"
    /\ d2 = "Empty"
    /\ r2 = "Empty"
    /\ isEmpty1 = FALSE
    /\ isFinite1 = TRUE
    /\ isEnum1 = TRUE
    /\ eqResult = TRUE

SpaceEmpty(d, r) == d # "Empty" /\ r = "Empty"
SpaceSingletonEmptyDom(d) == d = "Empty"

Evaluate(a1, b1, a2, b2) ==
    /\ phase = 0
    /\ phase' = 1
    /\ d1' = a1
    /\ r1' = b1
    /\ d2' = a2
    /\ r2' = b2
    /\ LET e1 == SpaceEmpty(a1, b1)
           e2 == SpaceEmpty(a2, b2)
           s1 == SpaceSingletonEmptyDom(a1)
           s2 == SpaceSingletonEmptyDom(a2)
           fin1 == IF BUG_INF_EMPTY_RANGE
                   THEN a1 # "Inf" /\ b1 # "Inf"
                   ELSE s1 \/ e1 \/ (a1 # "Inf" /\ b1 # "Inf")
           en1 == IF BUG_INF_EMPTY_RANGE
                  THEN a1 # "Inf" /\ b1 # "Inf"
                  ELSE s1 \/ e1 \/ (a1 # "Inf" /\ b1 # "Inf")
           eq == IF BUG_EQ_SHORTCUT
                 THEN a1 = a2 /\ b1 = b2
                 ELSE IF e1 \/ e2 THEN e1 = e2
                      ELSE IF s1 \/ s2 THEN s1 = s2
                      ELSE a1 = a2 /\ b1 = b2
       IN /\ isEmpty1' = e1
          /\ isFinite1' = fin1
          /\ isEnum1' = en1
          /\ eqResult' = eq

Next ==
    \E a1, b1, a2, b2 \in Kinds : Evaluate(a1, b1, a2, b2)

InvEmptyRangeFiniteAndEnum ==
    (phase = 1 /\ d1 # "Empty" /\ r1 = "Empty") => (isEmpty1 /\ isFinite1 /\ isEnum1)

InvEmptyDomainFiniteAndEnum ==
    (phase = 1 /\ d1 = "Empty") => (~isEmpty1 /\ isFinite1 /\ isEnum1)

InvExtensionalEquality ==
    phase = 1 =>
        (eqResult <=>
            IF SpaceEmpty(d1, r1) \/ SpaceEmpty(d2, r2)
            THEN SpaceEmpty(d1, r1) = SpaceEmpty(d2, r2)
            ELSE IF SpaceSingletonEmptyDom(d1) \/ SpaceSingletonEmptyDom(d2)
            THEN SpaceSingletonEmptyDom(d1) = SpaceSingletonEmptyDom(d2)
            ELSE d1 = d2 /\ r1 = r2)
====
