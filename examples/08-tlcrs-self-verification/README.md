# Example 08 — Eating Our Own Dogfood: `tlc-rs` Verifying `tlc-rs`

Languages: **EN-US** | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. The Playful Story: The Surgeon Who Scanned Their Own Heart

Imagine building a hospital X-ray machine, testing it on seven patients, and forgetting to scan the machine's own power supply!
When we first wrote `tlc-rs`'s parallel `pause` checkpointing and `5W2H` verdict classifier directly in Rust, an adversarial audit uncovered classic concurrency and state-machine bugs:
1. **Self-Parented `TraceLog` (`C-1`)**: Re-queueing unexpanded worker batch items through `commit_batch` made a state point to *itself* as its own parent (`S -> S`), breaking `-recover`!
2. **Mid-Step `fps` Loss (`C-2`)**: Aborting a worker right after `fps.put(succ)` and before `enqueue(succ)` left `succ` marked "already visited" with its children never explored!
3. **Watchdog Impatience (`C-3`)**: The `3`-second hard-kill timer kept ticking while a large checkpoint was still saving to disk!
4. **Chatty Footer Loss & Early `TLCSet` Exit (`L-1`, `L-2`, `L-3`)**: A head-only `4,096`-line buffer lost the final success banner on chatty specs, while `TLCSet("exit", TRUE)` left states on the queue (`queue > 0`) yet claimed `proof=yes`!

Instead of patching Rust by trial and error, **we fed `tlc-rs`'s own protocols into `tlc-rs` (`1 ms` runtime!)**:

```mermaid
flowchart LR
    BUG["Buggy Rust Protocol<br/>(BuggyProtocol = TRUE)"] -->|"tlc-rs (1 ms)"| E12["EXIT 12: INVARIANT_VIOLATED<br/>Catches S -> S trace & false proof!"]
    FIX["Clean Boundary Protocol<br/>(BuggyProtocol = FALSE)"] -->|"tlc-rs -coverage 1 (2 ms)"| E0["EXIT 0: VALID_EXHAUSTIVE<br/>24 / 24 + 12 / 12 states proven!"]
    E0 --> RUST["Implemented in Rust<br/>(parallel.rs, watchdog.rs, parse.rs)"]
```

---

## 2. Three Self-Verification Models Inside This Folder

### Model A — `TlcrsPauseCheckpoint.tla` (`24` distinct states)
- **`TlcrsPauseCheckpoint_Buggy.cfg` (`BuggyProtocol = TRUE`)**: Fails `TraceNeverSelfParented` in `4` steps (`exit=12`, [`report-pause-buggy.tsv`](report-pause-buggy.tsv), [`explain-pause-buggy.txt`](explain-pause-buggy.txt)).
- **`TlcrsPauseCheckpoint.cfg` (`BuggyProtocol = FALSE`)**: Proves `5` concurrency invariants (`TraceNeverSelfParented`, `NoOrphanSeenSuccessorOnCheckpoint`, `NeverHardKilledDuringCheckpoint`, `NoPauseTimeSplitBrain`, `PauseGuaranteesSavedCheckpoint`) with `0` dead actions ([`report-pause.tsv`](report-pause.tsv)).

### Model B — `TlcrsVerdictSoundness.tla` (`15` distinct states)
- **`TlcrsVerdictSoundness_Buggy.cfg` (`BuggyClassifier = TRUE`)**: Fails `ChattyExhaustiveStillProves` / `CrossChannelParity` (`exit=12`, [`report-verdict-buggy.tsv`](report-verdict-buggy.tsv), [`explain-verdict-buggy.txt`](explain-verdict-buggy.txt)).
- **`TlcrsVerdictSoundness.cfg` (`BuggyClassifier = FALSE`)**: Proves `ProofImpliesZeroQueue`, `ChattyExhaustiveStillProves`, `NeverSilentZeroByteOutput`, and `CrossChannelParity` across `5W2H`, Coach, and `tlcrs.trace.v1` ([`report-verdict.tsv`](report-verdict.tsv)).

### Model C — `TlcrsAddonSecurityPolicy.tla` (`1,536` distinct states, PlusCal)
- **`TlcrsAddonSecurityPolicy_Buggy.cfg` (`BuggyConfinement = TRUE`)**: Catches `symlink_parent_missing_leaf` escaping `--tlcrs-mcp-root` (`NoRootEscape`, `exit=12`, [`report-addon-buggy.tsv`](report-addon-buggy.tsv)).
- **`TlcrsAddonSecurityPolicy.cfg` (`BuggyConfinement = FALSE`)**: Exhaustively proves `ClassicCliSovereignty` (zero interference with standalone CLI), `NoRootEscape`, `ReadonlyZeroDiskMutation`, `StatelessNoBackgroundState`, and `LeadingDashNeverExecutes` ([`report-addon.tsv`](report-addon.tsv)).
