---- MODULE TwoPhaseSettlementOk ----
EXTENDS Naturals

Banks == {"bankA", "bankB"}
VARIABLES bankState, tmState, tmPrepared, msgs

Init ==
    /\ bankState = [b \in Banks |-> "pending"]
    /\ tmState = "open"
    /\ tmPrepared = {}
    /\ msgs = {}

TMRcvPrepared(b) ==
    /\ tmState = "open"
    /\ [type |-> "Prepared", bank |-> b] \in msgs
    /\ tmPrepared' = tmPrepared \cup {b}
    /\ UNCHANGED <<bankState, tmState, msgs>>

TMCommit ==
    /\ tmState = "open"
    /\ tmPrepared = Banks
    /\ tmState' = "settled"
    /\ msgs' = msgs \cup {[type |-> "Settle"]}
    /\ UNCHANGED <<bankState, tmPrepared>>

TMAbort ==
    /\ tmState = "open"
    /\ tmState' = "reversed"
    /\ msgs' = msgs \cup {[type |-> "Reverse"]}
    /\ UNCHANGED <<bankState, tmPrepared>>

BankPrepare(b) ==
    /\ bankState[b] = "pending"
    /\ bankState' = [bankState EXCEPT ![b] = "prepared"]
    /\ msgs' = msgs \cup {[type |-> "Prepared", bank |-> b]}
    /\ UNCHANGED <<tmState, tmPrepared>>

BankAbort(b) ==
    /\ bankState[b] = "pending"
    /\ bankState' = [bankState EXCEPT ![b] = "reversed"]
    /\ UNCHANGED <<tmState, tmPrepared, msgs>>

BankRcvSettle(b) ==
    /\ [type |-> "Settle"] \in msgs
    /\ bankState' = [bankState EXCEPT ![b] = "settled"]
    /\ UNCHANGED <<tmState, tmPrepared, msgs>>

BankRcvReverse(b) ==
    /\ [type |-> "Reverse"] \in msgs
    /\ bankState' = [bankState EXCEPT ![b] = "reversed"]
    /\ UNCHANGED <<tmState, tmPrepared, msgs>>

Next ==
    \/ TMCommit
    \/ TMAbort
    \/ \E b \in Banks :
        TMRcvPrepared(b) \/ BankPrepare(b) \/ BankAbort(b)
        \/ BankRcvSettle(b) \/ BankRcvReverse(b)

RefinesAtomicSettlement ==
    \EE ledgerStatus :
        (ledgerStatus = "pending")
        /\ [](ledgerStatus \in {"pending", "prepared", "settled", "reversed"})
        /\ [][(ledgerStatus' = ledgerStatus)
              \/ (ledgerStatus = "pending" /\ ledgerStatus' \in {"prepared", "settled", "reversed"})
              \/ (ledgerStatus = "prepared" /\ ledgerStatus' \in {"settled", "reversed"})]_ledgerStatus
        /\ [](tmState = "settled" => ledgerStatus = "settled")
        /\ [](ledgerStatus = "settled" => \A b \in Banks : bankState[b] \in {"prepared", "settled"})
        /\ [](ledgerStatus = "settled" => ~(\E b \in Banks : bankState[b] = "reversed"))
====
