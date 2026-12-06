---- MODULE DiningPhilosophers ----
EXTENDS Integers

Philosophers == 0..2
LeftFork(p) == p
RightFork(p) == (p + 1) % 3

VARIABLES state, forkHolder

Init ==
    /\ state = [p \in Philosophers |-> "thinking"]
    /\ forkHolder = [f \in Philosophers |-> -1]

TakeLeft(p) ==
    /\ state[p] = "thinking"
    /\ forkHolder[LeftFork(p)] = -1
    /\ state' = [state EXCEPT ![p] = "hungry_with_left"]
    /\ forkHolder' = [forkHolder EXCEPT ![LeftFork(p)] = p]

TakeRight(p) ==
    /\ state[p] = "hungry_with_left"
    /\ forkHolder[RightFork(p)] = -1
    /\ state' = [state EXCEPT ![p] = "eating"]
    /\ forkHolder' = [forkHolder EXCEPT ![RightFork(p)] = p]

PutDownBoth(p) ==
    /\ state[p] = "eating"
    /\ state' = [state EXCEPT ![p] = "thinking"]
    /\ forkHolder' = [forkHolder EXCEPT ![LeftFork(p)] = -1, ![RightFork(p)] = -1]

Next ==
    \E p \in Philosophers :
        \/ TakeLeft(p)
        \/ TakeRight(p)
        \/ PutDownBoth(p)

NoSharedFork ==
    \A p, q \in Philosophers :
        (state[p] = "eating" /\ state[q] = "eating" /\ p # q) =>
            (LeftFork(p) # LeftFork(q) /\ LeftFork(p) # RightFork(q))
====
