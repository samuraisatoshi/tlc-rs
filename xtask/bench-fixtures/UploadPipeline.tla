--------------------------- MODULE UploadPipeline ---------------------------
(* EP-036: Upload Pipeline — Complete formal specification.
   
   Models:
   - 5 concurrent uploads with parallel arrival
   - Workers pick ANY message (Pub/Sub unordered)
   - W4 OCR rate limited (MaxOcrConcurrent)
   - W2 can fail permanently (corrupt ZIP) or transiently (GCS timeout)
   - W3 never blocks pipeline (D7)
   - W4 can fail (all providers timeout) — still publishes ocr.completed
   - W4 can crash (OOM) — ocrActive slot recovered via timeout
   - W5 can fail permanently (DB write error)
   - Pub/Sub retry modeled (transient failures return to queue)
   - DLQ modeled (messages exhausting retries go to dlq set)
*)

EXTENDS Integers, Sequences, FiniteSets

CONSTANTS
    Uploads,
    MaxOcrConcurrent,
    MaxRetries,
    FeatureEnabled

VARIABLES
    state,
    arrived,
    q1, q2, q3, q4,
    ocrActive,
    done,
    retries,
    dlq

vars == <<state, arrived, q1, q2, q3, q4, ocrActive, done, retries, dlq>>

States == {"waiting", "uploading", "finalized", "extracting",
           "metadata", "processing", "completed", "failed"}

Terminal == {"completed", "failed"}

QueueNames == {"q1", "q2", "q3", "q4"}

(* ====================================================================== *)
(* Type invariant                                                         *)
(* ====================================================================== *)

TypeOK ==
    /\ state \in [Uploads -> States]
    /\ arrived \subseteq Uploads
    /\ q1 \subseteq Uploads
    /\ q2 \subseteq Uploads
    /\ q3 \subseteq Uploads
    /\ q4 \subseteq Uploads
    /\ ocrActive \subseteq Uploads
    /\ done \subseteq Uploads
    /\ retries \in [Uploads -> 0..MaxRetries]
    /\ dlq \subseteq Uploads

(* ====================================================================== *)
(* Safety invariants                                                      *)
(* ====================================================================== *)

TerminalAbsorbing ==
    \A u \in done : state[u] \in Terminal

NoQueueOverlap ==
    \A u \in Uploads :
        Cardinality({u} \intersect q1) +
        Cardinality({u} \intersect q2) +
        Cardinality({u} \intersect q3) +
        Cardinality({u} \intersect q4) <= 1

OcrRateLimitRespected ==
    Cardinality(ocrActive) <= MaxOcrConcurrent

QueueStateConsistent ==
    /\ \A u \in q1 : state[u] = "finalized"
    /\ \A u \in q2 : state[u] = "extracting"
    /\ \A u \in q3 : state[u] = "metadata"
    /\ \A u \in q4 : state[u] = "processing"

\* DLQ uploads are in terminal state
DlqIsTerminal ==
    \A u \in dlq : state[u] = "failed"

\* ocrActive uploads must be in processing state
OcrActiveConsistent ==
    \A u \in ocrActive : state[u] = "processing"

Safety ==
    /\ TypeOK
    /\ TerminalAbsorbing
    /\ NoQueueOverlap
    /\ OcrRateLimitRespected
    /\ QueueStateConsistent
    /\ DlqIsTerminal
    /\ OcrActiveConsistent

(* ====================================================================== *)
(* Initial state                                                          *)
(* ====================================================================== *)

Init ==
    /\ state = [u \in Uploads |-> "waiting"]
    /\ arrived = {}
    /\ q1 = {}
    /\ q2 = {}
    /\ q3 = {}
    /\ q4 = {}
    /\ ocrActive = {}
    /\ done = {}
    /\ retries = [u \in Uploads |-> 0]
    /\ dlq = {}

(* ====================================================================== *)
(* Upload arrives                                                          *)
(* ====================================================================== *)

Arrive(u) ==
    /\ state[u] = "waiting"
    /\ state' = [state EXCEPT ![u] = "uploading"]
    /\ arrived' = arrived \union {u}
    /\ UNCHANGED <<q1, q2, q3, q4, ocrActive, done, retries, dlq>>

(* ====================================================================== *)
(* W1: Upload Ingress — uploading -> finalized                             *)
(* ====================================================================== *)

W1(u) ==
    /\ FeatureEnabled = TRUE
    /\ state[u] = "uploading"
    /\ u \in arrived
    /\ state' = [state EXCEPT ![u] = "finalized"]
    /\ q1' = q1 \union {u}
    /\ UNCHANGED <<arrived, q2, q3, q4, ocrActive, done, retries, dlq>>

(* ====================================================================== *)
(* W2: ZIP Extractor — success, permanent fail, transient fail             *)
(* ====================================================================== *)

W2(u) ==
    /\ u \in q1
    /\ state[u] = "finalized"
    /\ state' = [state EXCEPT ![u] = "extracting"]
    /\ q1' = q1 \ {u}
    /\ q2' = q2 \union {u}
    /\ retries' = [retries EXCEPT ![u] = 0]
    /\ UNCHANGED <<arrived, q3, q4, ocrActive, done, dlq>>

W2Fail(u) ==
    /\ u \in q1
    /\ state[u] = "finalized"
    /\ state' = [state EXCEPT ![u] = "failed"]
    /\ q1' = q1 \ {u}
    /\ done' = done \union {u}
    /\ UNCHANGED <<arrived, q2, q3, q4, ocrActive, retries, dlq>>

\* Transient failure: NACK, increment retry, back to queue
W2Retry(u) ==
    /\ u \in q1
    /\ state[u] = "finalized"
    /\ retries[u] < MaxRetries
    /\ retries' = [retries EXCEPT ![u] = @ + 1]
    /\ UNCHANGED <<state, arrived, q1, q2, q3, q4, ocrActive, done, dlq>>

\* Exhausted retries: move to DLQ
W2Dlq(u) ==
    /\ u \in q1
    /\ state[u] = "finalized"
    /\ retries[u] >= MaxRetries
    /\ state' = [state EXCEPT ![u] = "failed"]
    /\ q1' = q1 \ {u}
    /\ done' = done \union {u}
    /\ dlq' = dlq \union {u}
    /\ UNCHANGED <<arrived, q2, q3, q4, ocrActive, retries>>

(* ====================================================================== *)
(* W3: EXIF Reader — never blocks (D7)                                     *)
(* ====================================================================== *)

W3(u) ==
    /\ u \in q2
    /\ state[u] = "extracting"
    /\ state' = [state EXCEPT ![u] = "metadata"]
    /\ q2' = q2 \ {u}
    /\ q3' = q3 \union {u}
    /\ UNCHANGED <<arrived, q1, q4, ocrActive, done, retries, dlq>>

(* ====================================================================== *)
(* W4: OCR Processor — rate limited, can complete or crash                  *)
(* W4 ALWAYS publishes ocr.completed (D2), even on AI failure               *)
(* W4Crash models OOM/deploy — slot recovered via timeout                   *)
(* ====================================================================== *)

W4Start(u) ==
    /\ u \in q3
    /\ state[u] = "metadata"
    /\ Cardinality(ocrActive) < MaxOcrConcurrent
    /\ state' = [state EXCEPT ![u] = "processing"]
    /\ q3' = q3 \ {u}
    /\ ocrActive' = ocrActive \union {u}
    /\ UNCHANGED <<arrived, q1, q2, q4, done, retries, dlq>>

\* Normal completion (success or error — both publish to q4)
W4Complete(u) ==
    /\ u \in ocrActive
    /\ state[u] = "processing"
    /\ ocrActive' = ocrActive \ {u}
    /\ q4' = q4 \union {u}
    /\ UNCHANGED <<state, arrived, q1, q2, q3, done, retries, dlq>>

\* Crash recovery: slot timeout releases ocrActive, message back to q3
W4Crash(u) ==
    /\ u \in ocrActive
    /\ state[u] = "processing"
    /\ retries[u] < MaxRetries
    /\ state' = [state EXCEPT ![u] = "metadata"]
    /\ ocrActive' = ocrActive \ {u}
    /\ q3' = q3 \union {u}
    /\ retries' = [retries EXCEPT ![u] = @ + 1]
    /\ UNCHANGED <<arrived, q1, q2, q4, done, dlq>>

\* Crash after max retries: DLQ
W4CrashDlq(u) ==
    /\ u \in ocrActive
    /\ state[u] = "processing"
    /\ retries[u] >= MaxRetries
    /\ state' = [state EXCEPT ![u] = "failed"]
    /\ ocrActive' = ocrActive \ {u}
    /\ done' = done \union {u}
    /\ dlq' = dlq \union {u}
    /\ UNCHANGED <<arrived, q1, q2, q3, q4, retries>>

(* ====================================================================== *)
(* W5: Pipeline Finalizer                                                   *)
(* ====================================================================== *)

W5Ok(u) ==
    /\ u \in q4
    /\ state[u] = "processing"
    /\ state' = [state EXCEPT ![u] = "completed"]
    /\ q4' = q4 \ {u}
    /\ done' = done \union {u}
    /\ UNCHANGED <<arrived, q1, q2, q3, ocrActive, retries, dlq>>

W5Fail(u) ==
    /\ u \in q4
    /\ state[u] = "processing"
    /\ state' = [state EXCEPT ![u] = "failed"]
    /\ q4' = q4 \ {u}
    /\ done' = done \union {u}
    /\ UNCHANGED <<arrived, q1, q2, q3, ocrActive, retries, dlq>>

(* ====================================================================== *)
(* Legacy: feature disabled                                                *)
(* ====================================================================== *)

Legacy(u) ==
    /\ FeatureEnabled = FALSE
    /\ state[u] = "uploading"
    /\ u \in arrived
    /\ state' = [state EXCEPT ![u] = "completed"]
    /\ done' = done \union {u}
    /\ UNCHANGED <<arrived, q1, q2, q3, q4, ocrActive, retries, dlq>>

(* ====================================================================== *)
(* Next state                                                              *)
(* ====================================================================== *)

Next ==
    \E u \in Uploads :
        \/ Arrive(u)
        \/ W1(u)
        \/ W2(u) \/ W2Fail(u) \/ W2Retry(u) \/ W2Dlq(u)
        \/ W3(u)
        \/ W4Start(u) \/ W4Complete(u) \/ W4Crash(u) \/ W4CrashDlq(u)
        \/ W5Ok(u) \/ W5Fail(u)
        \/ Legacy(u)

Spec == Init /\ [][Next]_vars

=============================================================================
