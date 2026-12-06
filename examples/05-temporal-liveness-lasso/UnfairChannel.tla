---- MODULE UnfairChannel ----
EXTENDS Naturals

VARIABLES chan, delivered

vars == <<chan, delivered>>

Init ==
    /\ chan = "ready"
    /\ delivered = FALSE

Send ==
    /\ chan = "ready"
    /\ chan' = "in_transit"
    /\ UNCHANGED delivered

DropPacket ==
    /\ chan = "in_transit"
    /\ chan' = "lost"
    /\ UNCHANGED delivered

Retransmit ==
    /\ chan = "lost"
    /\ chan' = "in_transit"
    /\ UNCHANGED delivered

Deliver ==
    /\ chan = "in_transit"
    /\ chan' = "done"
    /\ delivered' = TRUE

Next ==
    \/ Send
    \/ DropPacket
    \/ Retransmit
    \/ Deliver

Spec ==
    Init /\ [][Next]_vars /\ WF_vars(Next)

EventualDelivery ==
    <>(delivered = TRUE)
====
