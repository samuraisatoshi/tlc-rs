---- MODULE TlcrsPauseCheckpoint ----
EXTENDS Naturals

CONSTANT BuggyProtocol

States == 1..3
Root == 1
ChildOf(s) == IF s < 3 THEN s + 1 ELSE 3

VARIABLES
    pc,
    current,
    fps,
    queue,
    restBatch,
    traceParent,
    pauseSignal,
    timeLimitHit,
    stage,
    chkptSaved,
    hardKilled

vars == <<
    pc, current, fps, queue, restBatch, traceParent,
    pauseSignal, timeLimitHit, stage, chkptSaved, hardKilled
>>

Init ==
    /\ pc = "pop"
    /\ current = 0
    /\ fps = {Root, 2}
    /\ queue = {Root}
    /\ restBatch = {2}
    /\ traceParent = [s \in States |-> IF s = Root THEN 0 ELSE IF s = 2 THEN 1 ELSE 0]
    /\ pauseSignal = FALSE
    /\ timeLimitHit = FALSE
    /\ stage = "bfs"
    /\ chkptSaved = FALSE
    /\ hardKilled = FALSE

RequestPause ==
    /\ stage = "bfs"
    /\ ~pauseSignal
    /\ (BuggyProtocol \/ ~timeLimitHit)
    /\ pauseSignal' = TRUE
    /\ UNCHANGED <<pc, current, fps, queue, restBatch, traceParent, timeLimitHit, stage, chkptSaved, hardKilled>>

TripTimeLimit ==
    /\ stage = "bfs"
    /\ ~timeLimitHit
    /\ ~pauseSignal
    /\ timeLimitHit' = TRUE
    /\ UNCHANGED <<pc, current, fps, queue, restBatch, traceParent, pauseSignal, stage, chkptSaved, hardKilled>>

PopState ==
    /\ stage = "bfs"
    /\ pc = "pop"
    /\ ~pauseSignal
    /\ ~timeLimitHit
    /\ queue # {}
    /\ \E s \in queue :
        /\ current' = s
        /\ queue' = queue \ {s}
        /\ pc' = "put_fps"
        /\ UNCHANGED <<fps, restBatch, traceParent, pauseSignal, timeLimitHit, stage, chkptSaved, hardKilled>>

PutSuccessorInFps ==
    /\ stage = "bfs"
    /\ pc = "put_fps"
    /\ LET succ == ChildOf(current)
       IN /\ fps' = fps \cup {succ}
          /\ pc' = "enqueue_succ"
          /\ UNCHANGED <<current, queue, restBatch, traceParent, pauseSignal, timeLimitHit, stage, chkptSaved, hardKilled>>

ResolveSuccessorStep ==
    /\ stage = "bfs"
    /\ pc = "enqueue_succ"
    /\ IF BuggyProtocol /\ pauseSignal
       THEN /\ queue' = queue \cup {current}
            /\ pc' = "flush_rest"
            /\ UNCHANGED <<current, fps, restBatch, traceParent, pauseSignal, timeLimitHit, stage, chkptSaved, hardKilled>>
       ELSE LET succ == ChildOf(current)
            IN /\ IF traceParent[succ] = 0 /\ succ # Root
                  THEN /\ queue' = queue \cup {succ}
                       /\ traceParent' = [traceParent EXCEPT ![succ] = current]
                  ELSE /\ UNCHANGED <<queue, traceParent>>
               /\ pc' = IF pauseSignal \/ timeLimitHit \/ (queue' = {} /\ restBatch = {})
                        THEN "flush_rest"
                        ELSE "pop"
               /\ UNCHANGED <<current, fps, restBatch, pauseSignal, timeLimitHit, stage, chkptSaved, hardKilled>>

BoundaryStopFromPop ==
    /\ stage = "bfs"
    /\ pc = "pop"
    /\ (pauseSignal \/ timeLimitHit \/ queue = {})
    /\ pc' = "flush_rest"
    /\ UNCHANGED <<current, fps, queue, restBatch, traceParent, pauseSignal, timeLimitHit, stage, chkptSaved, hardKilled>>

FlushRestBatch ==
    /\ stage = "bfs"
    /\ pc = "flush_rest"
    /\ queue' = queue \cup restBatch
    /\ restBatch' = {}
    /\ traceParent' = IF BuggyProtocol /\ pauseSignal
                      THEN [s \in States |-> IF s \in restBatch THEN s ELSE traceParent[s]]
                      ELSE traceParent
    /\ stage' = IF pauseSignal /\ ~timeLimitHit THEN "checkpoint" ELSE "done"
    /\ pc' = "halted"
    /\ UNCHANGED <<current, fps, pauseSignal, timeLimitHit, chkptSaved, hardKilled>>

WriteCheckpointOrKill ==
    /\ stage = "checkpoint"
    /\ IF BuggyProtocol
       THEN \/ /\ hardKilled' = TRUE
               /\ chkptSaved' = FALSE
            \/ /\ hardKilled' = FALSE
               /\ chkptSaved' = TRUE
       ELSE /\ hardKilled' = FALSE
            /\ chkptSaved' = TRUE
    /\ stage' = "done"
    /\ UNCHANGED <<pc, current, fps, queue, restBatch, traceParent, pauseSignal, timeLimitHit>>

Completed ==
    /\ stage = "done"
    /\ UNCHANGED vars

Next ==
    \/ RequestPause
    \/ TripTimeLimit
    \/ PopState
    \/ PutSuccessorInFps
    \/ ResolveSuccessorStep
    \/ BoundaryStopFromPop
    \/ FlushRestBatch
    \/ WriteCheckpointOrKill
    \/ Completed

TraceNeverSelfParented ==
    \A s \in States : traceParent[s] # s

NoOrphanSeenSuccessorOnCheckpoint ==
    chkptSaved =>
        \A s \in fps : (s = Root) \/ (traceParent[s] > 0 /\ traceParent[s] # s)

NeverHardKilledDuringCheckpoint ==
    ~hardKilled

NoPauseTimeSplitBrain ==
    stage = "done" => ~(pauseSignal /\ timeLimitHit)

PauseGuaranteesSavedCheckpoint ==
    (stage = "done" /\ pauseSignal) => chkptSaved
====
