---- MODULE TokenBucket ----
EXTENDS Naturals

CONSTANT MaxBurst, BuggyRefill

(* --algorithm TokenBucket {
  variables
    tokens = MaxBurst,
    served = 0;
  {
    Run:
      while (served < 4) {
        either {
          when tokens > 0;
          tokens := tokens - 1;
          served := served + 1;
        } or {
          if (BuggyRefill) {
            when tokens <= MaxBurst;
            tokens := tokens + 1;
          } else {
            when tokens < MaxBurst;
            tokens := tokens + 1;
          }
        }
      }
  }
} *)
\* BEGIN TRANSLATION (chksum(pcal) = "8b478840" /\ chksum(tla) = "6c867ad5")
VARIABLES tokens, served, pc

vars == << tokens, served, pc >>

Init == (* Global variables *)
        /\ tokens = MaxBurst
        /\ served = 0
        /\ pc = "Run"

Run == /\ pc = "Run"
       /\ IF served < 4
             THEN /\ \/ /\ tokens > 0
                        /\ tokens' = tokens - 1
                        /\ served' = served + 1
                     \/ /\ IF BuggyRefill
                              THEN /\ tokens <= MaxBurst
                                   /\ tokens' = tokens + 1
                              ELSE /\ tokens < MaxBurst
                                   /\ tokens' = tokens + 1
                        /\ UNCHANGED served
                  /\ pc' = "Run"
             ELSE /\ pc' = "Done"
                  /\ UNCHANGED << tokens, served >>

(* Allow infinite stuttering to prevent deadlock on termination. *)
Terminating == pc = "Done" /\ UNCHANGED vars

Next == Run
           \/ Terminating

Spec == Init /\ [][Next]_vars

Termination == <>(pc = "Done")

\* END TRANSLATION 

TypeOK ==
    /\ tokens \in 0..(MaxBurst + 1)
    /\ served \in 0..4

NeverExceedMaxBurst ==
    tokens <= MaxBurst

====
