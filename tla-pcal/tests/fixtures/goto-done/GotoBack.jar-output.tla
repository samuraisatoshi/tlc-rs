---------------------------- MODULE GotoBack ----------------------------
EXTENDS Naturals
(* --algorithm GotoBack {
  variables x = 0;
  process (P \in {1})
  {
a0: while (TRUE) { goto a0 }
  }
}
*)
\* BEGIN TRANSLATION (chksum(pcal) = "419ffd9f" /\ chksum(tla) = "dba3fd77")
VARIABLES x, pc

vars == << x, pc >>

ProcSet == ({1})

Init == (* Global variables *)
        /\ x = 0
        /\ pc = [self \in ProcSet |-> "a0"]

a0(self) == /\ pc[self] = "a0"
            /\ pc' = [pc EXCEPT ![self] = "a0"]
            /\ x' = x

P(self) == a0(self)

Next == (\E self \in {1}: P(self))

Spec == Init /\ [][Next]_vars

\* END TRANSLATION 
====
