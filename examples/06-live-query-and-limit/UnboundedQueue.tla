---- MODULE UnboundedQueue ----
EXTENDS Naturals, Sequences

VARIABLES queue, nextId

Init ==
    /\ queue = <<>>
    /\ nextId = 1

Produce ==
    /\ queue' = Append(queue, nextId)
    /\ nextId' = nextId + 1

Consume ==
    /\ Len(queue) > 0
    /\ queue' = Tail(queue)
    /\ UNCHANGED nextId

Next ==
    \/ Produce
    \/ Consume

MonotonicIds ==
    \A i \in 1..Len(queue) : queue[i] < nextId
====
