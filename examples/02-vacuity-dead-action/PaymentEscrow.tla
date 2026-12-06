---- MODULE PaymentEscrow ----
EXTENDS Naturals

VARIABLES status, buyer, seller, escrow

vars == <<status, buyer, seller, escrow>>

Init ==
    /\ status = "created"
    /\ buyer = 100
    /\ seller = 0
    /\ escrow = 0

FundEscrow ==
    /\ status = "created"
    /\ buyer >= 100
    /\ status' = "funded"
    /\ buyer' = buyer - 100
    /\ escrow' = escrow + 100
    /\ UNCHANGED seller

ReleaseEscrow ==
    /\ status = "funded"
    /\ status' = "settled"
    /\ seller' = seller + escrow
    /\ escrow' = 0
    /\ UNCHANGED buyer

RefundOnExpired ==
    /\ status = "expired"
    /\ status' = "refunded"
    /\ buyer' = buyer + escrow
    /\ escrow' = 0
    /\ UNCHANGED seller

Completed ==
    /\ status \in {"settled", "refunded"}
    /\ UNCHANGED vars

Next ==
    \/ FundEscrow
    \/ ReleaseEscrow
    \/ RefundOnExpired
    \/ Completed

ConservationOfFunds ==
    buyer + seller + escrow = 100
====
