---------------------------- MODULE PcCall ----------------------------
EXTENDS Naturals
(* --algorithm PcCall {
  variables x = 0;
  procedure Foo()
  {
p0: skip
  };
  process (P \in {1})
  {
a0: while (TRUE) { x := x + 1; call Foo() }
  }
}
*)
\* BEGIN TRANSLATION (chksum(pcal) = "591752d4" /\ chksum(tla) = "bcd0a3db")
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
            /\ stack' = [stack EXCEPT ![self] = << [ procedure |->  "Foo",
                                                     pc        |->  "a0" ] >>
                                                 \o stack[self]]
            /\ pc' = [pc EXCEPT ![self] = "p0"]

P(self) == a0(self)

Next == (\E self \in ProcSet: Foo(self))
           \/ (\E self \in {1}: P(self))

Spec == Init /\ [][Next]_vars

\* END TRANSLATION 
====
