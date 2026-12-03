# CD-TLARS-093 — the release build was not the shipped build

Problema: every performance card from CD-TLARS-078 to CD-TLARS-090 measured `cargo build --release`.
The repo ships a different binary, made by `xtask/generators/build_pgo.sh` (CD-TLARS-025). The gap
against the jar was therefore measured against a binary that is 16% slower than the real one.

Causa: the PGO script exists since CD-TLARS-025 and the vault records 15–23% from it
(`CD-TLARS-025-desempenho-da-busca.md`, `v2.0-spike.md`). No ruler used it. The performance work
of the last cards took `target/release/tlc-rs` as "the port", and that binary has no profile.

Efeito: the recorded ratio port/jar of 1,31× CPU was too high by about 16%. Decisions taken on that
number — the arena spike, the IR card — were taken on a handicapped baseline.

Solução: measure the repo script itself, with the measured load held out of its training set, and
make that binary the reference for every timing measurement. `-C target-cpu=native` was measured
too and rejected: +0,4%, below the floor.

Resultado (`v0.1.17`, `MCLamportMutex`, 4 repetitions, 8 runs per side, load ~4):

| Side | CPU seconds, all runs | median |
|---|---|---|
| plain release | 32,05 32,15 32,17 32,24 32,30 32,35 32,50 32,50 | 32,20 |
| `build_pgo.sh` | 26,95 26,96 27,01 27,01 27,02 27,13 27,16 27,17 | 27,02 |

- **−16,3%**, and the effect is 11× the dispersion (base spread 1,4%, PGO spread 0,8%).
- `MCLamportMutex` is **not** in the training set: the script trains on `xtask/bench-fixtures` and
  `xtask/cli-fixtures`. So the number is a held-out result, not a fit.
- Held-out check on `Grid`: base 2,41 / 2,41 / 2,37 / 2,41 / 2,44 / 2,37 against PGO
  2,08 / 2,09 / 2,07 / 2,07 / 2,08 / 2,07 — **−13,9%**.
- A second profile, trained on `MCLamportMutex`, `UploadPipeline` and `Goldbach`, gave −18,5% on
  `MCLamportMutex`. It was rejected: training on the measured load inflates the number.
- Output identical: totals 2.729.079 / 724.274, depth 61, and the raw diff carries only pid,
  binary path and timestamps.
- `-C target-cpu=native` alone: median 32,75 against base 32,63 — **+0,4%**, no gain.

Consequence for the thread work: the single-thread baseline is about 18,1 s CPU, not 22,91 s. The
target of 2,55 s is therefore **7,1×** of parallel speedup, not 8,98×.
