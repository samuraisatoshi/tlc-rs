---------------------------- MODULE PcPlus ----------------------------
EXTENDS Naturals
(* --algorithm PcPlus {
  variables x = 0;
  process (P \in {1})
  {
a0:+ while (TRUE) { x := x + 1 }
  }
}
*)
\* BEGIN TRANSLATION (chksum(pcal) = "94a7554b" /\ chksum(tla) = "6eb60513")
VARIABLES x, pc

vars == << x, pc >>

ProcSet == ({1})

Init == (* Global variables *)
        /\ x = 0
        /\ pc = [self \in ProcSet |-> "a0"]

a0(self) == /\ pc[self] = "a0"
            /\ x' = x + 1
            /\ pc' = [pc EXCEPT ![self] = "a0"]

P(self) == a0(self)

Next == (\E self \in {1}: P(self))

Spec == Init /\ [][Next]_vars

\* END TRANSLATION 
====
