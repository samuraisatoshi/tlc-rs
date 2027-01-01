---- MODULE WitnessWaypoints ----
EXTENDS Naturals

CONSTANTS UseProductSpace, TruncatedSearch, GuardExhaustiveFlag

VARIABLES node, stage, decided, verdict

vars == <<node, stage, decided, verdict>>

Nodes == {"s0", "s1_dead", "s1_mid", "s1_ok", "s2_goal"}

P1Nodes == {"s1_dead", "s1_ok"}
P2Nodes == {"s2_goal"}

Edge(u, v) ==
    \/ (u = "s0" /\ v = "s1_dead")
    \/ (u = "s0" /\ v = "s1_mid")
    \/ (u = "s1_mid" /\ v = "s1_ok")
    \/ (u = "s1_ok" /\ v = "s2_goal")

ProductReachesP2 ==
    IF TruncatedSearch THEN FALSE ELSE TRUE

SearchFindsP2 ==
    IF TruncatedSearch THEN FALSE
    ELSE IF UseProductSpace THEN TRUE
    ELSE FALSE

Init ==
    /\ node = "s0"
    /\ stage = 0
    /\ decided = FALSE
    /\ verdict = "pending"

Step ==
    /\ ~decided
    /\ \E next \in Nodes :
        /\ Edge(node, next)
        /\ node' = next
        /\ stage' = IF stage = 0 /\ next \in P1Nodes THEN 1
                    ELSE IF stage = 1 /\ next \in P2Nodes THEN 2
                    ELSE stage
        /\ decided' = FALSE
        /\ verdict' = "pending"

Finish ==
    /\ ~decided
    /\ UNCHANGED <<node, stage>>
    /\ decided' = TRUE
    /\ verdict' =
        IF SearchFindsP2 THEN "found"
        ELSE IF TruncatedSearch /\ GuardExhaustiveFlag THEN "inconclusive_bounded"
        ELSE "unreachable_exhaustive"

Next == Step \/ Finish

Spec == Init /\ [][Next]_vars

TypeOK ==
    /\ node \in Nodes
    /\ stage \in 0..2
    /\ decided \in BOOLEAN
    /\ verdict \in {"pending", "found", "inconclusive_bounded", "unreachable_exhaustive"}

SoundWitness ==
    (decided /\ verdict = "unreachable_exhaustive") =>
        (~TruncatedSearch /\ ~ProductReachesP2)
====
