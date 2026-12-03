---- MODULE Wallet ----
\* Teste de carga de função com EXCEPT e quantificador existencial, no formato da especificação
\* CD-405 do ASB (economia de crédito de API), com o contador de transações limitado por CONSTRAINT.
EXTENDS Integers, FiniteSets, Sequences
CONSTANTS MaxTenants, MaxBalance, MaxTx
VARIABLES wallet, txCount
TypeInvariant ==
  /\ wallet \in [1..MaxTenants -> 0..MaxBalance]
  /\ txCount \in Nat
InvNonNegative == \A t \in 1..MaxTenants : wallet[t] >= 0
Init ==
  /\ wallet = [t \in 1..MaxTenants |-> 0]
  /\ txCount = 0
Refill(t, amt) ==
  /\ amt > 0
  /\ wallet[t] + amt <= MaxBalance
  /\ wallet' = [wallet EXCEPT ![t] = @ + amt]
  /\ txCount' = txCount + 1
Debit(t, amt) ==
  /\ amt > 0
  /\ wallet[t] >= amt
  /\ wallet' = [wallet EXCEPT ![t] = @ - amt]
  /\ txCount' = txCount + 1
DebitFails(t, amt) ==
  /\ amt > 0
  /\ wallet[t] < amt
  /\ UNCHANGED <<wallet, txCount>>
Next ==
  \/ \E t \in 1..MaxTenants, amt \in 1..10 : Refill(t, amt)
  \/ \E t \in 1..MaxTenants, amt \in 1..10 : Debit(t, amt)
  \/ \E t \in 1..MaxTenants, amt \in 1..10 : DebitFails(t, amt)
Spec == Init /\ [][Next]_<<wallet, txCount>>
Bound == txCount <= MaxTx
====
