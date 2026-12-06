# Example 03 — Two Fans & One Last Concert Seat (`BrokenMutex`)

Languages: **EN-US** | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. The Everyday Story: The Double-Sold VIP Seat

Only **one** front-row seat (`1A`) is left for tonight's concert (`lockFree = TRUE`).
Two fans — **Alice (`p1`)** and **Bob (`p2`)** — tap "Buy Now" at the exact same moment:
1. Alice's phone asks the server: *"Is Seat `1A` free?"* (`ObserveFree(p1)`). Server replies: **"Yes!"**
2. Half a millisecond later — **before Alice's payment saves** — Bob's phone asks: *"Is Seat `1A` free?"* (`ObserveFree(p2)`). Because Alice hasn't marked it sold yet, the server replies: **"Yes!"**
3. Alice marks Seat `1A` sold and walks into the VIP section (`EnterCS(p1)`).
4. Bob marks Seat `1A` sold and walks into the **exact same VIP seat** (`EnterCS(p2)`)!

Two angry fans, one chair, and a very embarrassed stadium manager.

---

## 2. Where This Bites You in Real Backend Systems

Every backend developer has accidentally written this **Check-Then-Act (TOCTOU)** bug at least once:

```python
# BUG: Checking in Step A and updating in Step B without an atomic lock!
if redis.get("seat_1A_free") == "true":      # <- ObserveFree (both p1 and p2 pass!)
    redis.set("seat_1A_free", "false")       # <- EnterCS (both p1 and p2 enter!)
    charge_credit_card(user)
```

In QA, one tester clicking in a browser **never** triggers that microsecond gap. `tlc-rs` tests **every possible thread interleaving** and blows the bug wide open in `2 ms`!

```mermaid
sequenceDiagram
    participant P1 as Alice (p1)
    participant DB as lockFree Flag
    participant P2 as Bob (p2)
    Note over P1,P2: Step 1 (Init): lockFree = TRUE
    P1->>DB: Step 2: ObserveFree(p1) -> sees TRUE!
    P2->>DB: Step 3: ObserveFree(p2) -> STILL sees TRUE!
    P1->>DB: Step 4: EnterCS(p1) -> sets lockFree = FALSE (p1 in "cs")
    P2->>DB: Step 5: EnterCS(p2) -> enters "cs" too! BOOM (exit=12)
```

---

## 3. Decoding `BrokenMutex.tla` into Everyday Code

| TLA+ Snippet in `BrokenMutex.tla` | Plain Code Meaning |
|---|---|
| `pc = [p \in Proc \|-> "idle"]` | `pc = { p1: "idle", p2: "idle" }` (where each thread is standing right now) |
| `ObserveFree(p)` (`lines 12-16`) | Checks `lockFree = TRUE` and moves `pc[p]` to `"entering"`, **leaving `lockFree` `TRUE`!** |
| `EnterCS(p)` (`lines 18-21`) | Moves `pc[p]` from `"entering"` into `"cs"` without re-checking `lockFree`! |
| `(pc[p] = "cs" /\ pc[q] = "cs") => p = q` | *"If Worker `p` and Worker `q` are both inside `"cs"`, they must be the same worker!"* |

---

## 4. Why `BrokenMutex.cfg` Uses Exactly Two Threads

```text
INIT Init
NEXT Next
CONSTANT Proc = {p1, p2}
INVARIANT MutualExclusion
```

- **Why `{p1, p2}` instead of `16` threads?**: Two people are all it takes to sit on the same chair! Keeping `Proc` at `{p1, p2}` shrinks the search to `9` distinct states so the counterexample trace is short, crystal-clear, and effortless to read.

---

## 5. Watching the Crash in `report.tsv` (`STEP_DELTA`)

Notice how `STEP_DELTA` prints **only the field that changed** on each frame, saving tokens for LLMs and eye strain for humans:

1. **Step 1 (`<Init>`)**: `pc=(p1 :> "idle" @@ p2 :> "idle"); lockFree=TRUE` — Seat is open.
2. **Step 2 (`ObserveFree`)**: `pc=(p1 :> "entering" @@ p2 :> "idle")` — Alice saw it open!
3. **Step 3 (`ObserveFree`)**: `pc=(p1 :> "entering" @@ p2 :> "entering")` — Bob saw it open too!
4. **Step 4 (`EnterCS`)**: `pc=(p1 :> "cs" @@ p2 :> "entering"); lockFree=FALSE` — Alice sits down.
5. **Step 5 (`EnterCS`)**: `pc=(p1 :> "cs" @@ p2 :> "cs")` — **CRASH (`exit=12`, `INVARIANT_VIOLATED`)**: Bob sits on Alice's lap!

- **How to fix it**: Merge `ObserveFree` and `EnterCS` into one atomic Compare-And-Swap (`CAS` / `SELECT ... FOR UPDATE`) step where checking `lockFree = TRUE` and setting `lockFree' = FALSE` happen together!
