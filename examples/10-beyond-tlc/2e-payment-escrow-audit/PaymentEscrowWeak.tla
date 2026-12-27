---- MODULE PaymentEscrowWeak ----
EXTENDS Naturals

VARIABLES status, escrowBalance, auditNonce
vars == <<status, escrowBalance, auditNonce>>

Init ==
    /\ status = "held"
    /\ escrowBalance = 100
    /\ auditNonce = 0

Release ==
    /\ status = "held"
    /\ status' = "released"
    /\ escrowBalance' = 0
    /\ UNCHANGED auditNonce

Hold ==
    /\ status = "released"
    /\ UNCHANGED vars

Next == Release \/ Hold
Safety == TRUE
====
