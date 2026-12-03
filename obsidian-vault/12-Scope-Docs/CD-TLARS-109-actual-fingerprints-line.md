---
card: CD-TLARS-109
epic: EP-TLA-RS
sprint: SP-TLARS-081
status: done
tags:
    - paridade
    - fingerprint
    - regua
---
# CD-TLARS-109: the actual-fingerprints line equals the jar's, and the ruler sees it

## Problem
- With `-fp 0 -seed 1` and one worker on MCLamportMutex, the jar prints `based on the actual fingerprints: val = 4.3E-8`.
- The port printed 3.2E-7.
- The rulers masked both probability lines. No ruler saw the difference.

## Cause
- The jar uses `MultiFPSet` with `fpBits = 1` (`FPSetConfiguration.java:17`).
- The top bit of a fingerprint picks one of two nested sets (`MultiFPSet.java:109`).
- `checkFPs` is the minimum over the nested sets (`MultiFPSet.java:156-166`).
- The port kept one flat list of masked values. Its minimum distance was 3,121,026. The jar minimum, per set, is 23,472,918.
- Two fingerprints that differ only in the top bit are two states in the jar. They were one state in the port.

## What changed
- `tla-check/src/store/fingerprints.rs`: the set keeps the full 64-bit fingerprint. `min_distance` measures only between neighbours with the same top bit. Commit `6a9c36e`.
- `xtask/src/domain/normalizer.rs`: `normalize_run_fixed_fp` keeps both probability lines. `normalize_run` masks both, as before.
- `xtask/src/domain/cli_census.rs`: `canonical_text` (corpus and oracle) uses the fixed mode. `canonical_text_masked` (directed cases) keeps the mask.
- `xtask/generators/perf_parallel.py`: no mask on the probability lines.
- `golden/cli-corpus.tsv` (172 rows) and `golden/examples/*` rebuilt from fresh jar runs. Commits `56e5dc9` and `fa0205c`.

## Rules learned
- A mask change is a golden change. Plan a jar run before the edit.
- A jar run without `-fp` gives two values. The pair leaves the census as unstable. A random value cannot enter the golden.
- Directed cases do not fix `-fp`. Their text stays masked.

## Measured
| Check | Old binary v0.1.22 | New binary |
|---|---|---|
| cli-check, main corpus | 293 of 295 equal | 295 of 295 |
| cli-check, examples corpus | 21 of 22 equal | 22 of 22 |
| decisions | not run | 294 of 294 |
| directed cases | not run | 87 of 87 |
| MCLamportMutex, perf_parallel.py, one worker | DIFERENTE | igual |

- The two old-binary differences in the main corpus are `suite/test27` and `suite/test33`.
- The examples difference is `CoffeeCan1000Beans`.
- DFID: one small case (`Ok.tla`, `-dfid 10`). Jar and port both print 2.9E-19. The jar DFID uses `MemFPIntSet`, a single set.

## Limits
- Only 4 of 293 main pairs print the actual-fingerprints line. The jar prints it only when a nested set holds two fingerprints.
- The examples corpus is a wave of 25 specs, not the whole corpus.
- Exclusions, all older than this card:
  - timeouts: `checkpoint/InfiniteStateSpace`, `CarTalkPuzzle Model_3`, `MCCheckpointCoordination`, `CoffeeCan3000Beans`
  - jar not reproducible: `EWD840/MC06`
  - user Java class: `UserModuleOverride`
  - verdict only: `EWD840/MC`, `VoteProof/MC`
- No test covers `-dfid` with many states.
