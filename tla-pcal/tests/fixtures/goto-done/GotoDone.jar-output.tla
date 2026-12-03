---------------------------- MODULE GotoDone ----------------------------
EXTENDS Naturals
(* --algorithm GotoDone {
  variables x = 0;
  process (P \in {1})
  {
a0: while (TRUE) { goto Done }
  }
}
*)
\* BEGIN TRANSLATION (chksum(pcal) = "85136851" /\ chksum(tla) = "aab4201e")
VARIABLES x, pc

vars == << x, pc >>

ProcSet == ({1})

Init == (* Global variables *)
        /\ x = 0
        /\ pc = [self \in ProcSet |-> "a0"]

a0(self) == /\ pc[self] = "a0"
            /\ pc' = [pc EXCEPT ![self] = "Done"]
            /\ x' = x

P(self) == a0(self)

(* Allow infinite stuttering to prevent deadlock on termination. *)
Terminating == /\ \A self \in ProcSet: pc[self] = "Done"
               /\ UNCHANGED vars

Next == (\E self \in {1}: P(self))
           \/ Terminating

Spec == Init /\ [][Next]_vars

Termination == <>(\A self \in ProcSet: pc[self] = "Done")

\* END TRANSLATION 
====
