---- MODULE Params ----
\* Teste de carga de quantificador existencial com cinco variáveis ligadas e guarda, no formato
\* da especificação CD-404 do ASB (grupo de parâmetros de integração), com intervalos reduzidos.
EXTENDS Integers, FiniteSets
VARIABLES configured, territories, days, rowsSync, rowsDownload, rpm
TypeInvariant ==
  /\ configured \in BOOLEAN
  /\ territories \in Nat
  /\ days \in Nat
  /\ rowsSync \in Nat
  /\ rowsDownload \in Nat
  /\ rpm \in Nat
InvAllParamsPositive ==
  configured =>
    /\ territories >= 1 /\ days >= 1 /\ rowsSync >= 1 /\ rowsDownload >= 1 /\ rpm >= 1
InvSyncLtDownload == configured => rowsSync < rowsDownload
Init ==
  /\ configured = FALSE /\ territories = 0 /\ days = 0
  /\ rowsSync = 0 /\ rowsDownload = 0 /\ rpm = 0
Seed ==
  /\ ~configured
  /\ territories' = 5 /\ days' = 7 /\ rowsSync' = 8 /\ rowsDownload' = 20 /\ rpm' = 10
  /\ configured' = TRUE
Update(t, d, rs, rd, r) ==
  /\ configured
  /\ t >= 1 /\ d >= 1 /\ rs >= 1 /\ rd > rs /\ r >= 1
  /\ territories' = t /\ days' = d /\ rowsSync' = rs /\ rowsDownload' = rd /\ rpm' = r
  /\ UNCHANGED configured
Next ==
  \/ Seed
  \/ \E t \in 1..3, d \in 1..4, rs \in 1..5, rd \in 2..8, r \in 1..6 :
       Update(t, d, rs, rd, r)
Spec == Init /\ [][Next]_<<configured, territories, days, rowsSync, rowsDownload, rpm>>
====
