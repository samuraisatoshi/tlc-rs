---- MODULE PaymentEscrowStrong ----
EXTENDS Naturals

CONSTANTS Accounts, TotalFunds
VARIABLES status, escrow, paid, failed
vars == <<status, escrow, paid, failed>>

Init ==
    /\ status = [a \in Accounts |-> "held"]
    /\ escrow = TotalFunds
    /\ paid = 0
    /\ failed = {}

Release(a) ==
    /\ status[a] = "held"
    /\ escrow > 0
    /\ status' = [status EXCEPT ![a] = "released"]
    /\ escrow' = escrow - 1
    /\ paid' = paid + 1
    /\ UNCHANGED failed

RefundTimeout(a) ==
    /\ status[a] = "held"
    /\ escrow > 0
    /\ status' = [status EXCEPT ![a] = "refunded"]
    /\ failed' = failed \cup {a}
    /\ UNCHANGED <<escrow, paid>>

RetryRefund(a) ==
    /\ a \in failed
    /\ status[a] = "refunded"
    /\ status' = [status EXCEPT ![a] = "held"]
    /\ failed' = failed \ {a}
    /\ UNCHANGED <<escrow, paid>>

Next ==
    \/ \E a \in Accounts : Release(a) \/ RefundTimeout(a) \/ RetryRefund(a)
    \/ (\A a \in Accounts : status[a] = "released") /\ UNCHANGED vars

ConservationInv ==
    /\ escrow + paid = TotalFunds
    /\ (failed = {}) \/ (\E a \in failed : status[a] = "refunded")
====
