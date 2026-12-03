------------------------------ MODULE Broken -------------------------------
EXTENDS Naturals

(* --algorithm Broken
   variables x = 0;
   begin
     a skip;
   end algorithm
*)
\* BEGIN TRANSLATION (chksum(pcal) = "9ea2cc5c" /\ chksum(tla) = "71a18232")
VARIABLES x, pc

vars == << x, pc >>

Init == (* Global variables *)
        /\ x = 0
        /\ pc = "a"

a == /\ pc = "a"
     /\ x' = 1
     /\ pc' = "Doen"

(* Allow infinite stuttering to prevent deadlock on termination. *)
Terminating == pc = "Done" /\ UNCHANGED vars

Next == a
           \/ Terminating

Spec == Init /\ [][Next]_vars

Termination == <>(pc = "Done")

\* END TRANSLATION 
=============================================================================
