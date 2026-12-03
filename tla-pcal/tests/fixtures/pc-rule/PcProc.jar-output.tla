---------------------------- MODULE PcProc ----------------------------
EXTENDS Naturals
(* --algorithm PcProc {
  variables x = 0;
  procedure Foo()
  {
p0: skip
  };
  process (P \in {1})
  {
a0: while (TRUE) { x := x + 1 }
  }
}
*)
\* BEGIN TRANSLATION (chksum(pcal) = "5c3198c" /\ chksum(tla) = "f69933a")
VARIABLES x, pc, stack

vars == << x, pc, stack >>

ProcSet == ({1})

Init == (* Global variables *)
        /\ x = 0
        /\ stack = [self \in ProcSet |-> << >>]
        /\ pc = [self \in ProcSet |-> "a0"]

p0(self) == /\ pc[self] = "p0"
            /\ TRUE
            /\ pc' = [pc EXCEPT ![self] = "Error"]
            /\ UNCHANGED << x, stack >>

Foo(self) == p0(self)

a0(self) == /\ pc[self] = "a0"
            /\ x' = x + 1
            /\ pc' = [pc EXCEPT ![self] = "a0"]
            /\ stack' = stack

P(self) == a0(self)

Next == (\E self \in ProcSet: Foo(self))
           \/ (\E self \in {1}: P(self))

Spec == Init /\ [][Next]_vars

\* END TRANSLATION 
====
