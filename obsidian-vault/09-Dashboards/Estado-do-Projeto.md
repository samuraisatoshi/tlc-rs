---
atualizado: "2026-12-03"
projeto: tla-rs
repositorio: samuraisatoshi/tlc-rs
tipo: dashboard
---
# Project state

This note is the measured picture of what the port delivers.
The fine progress lives on the ASB board (`TLA-RS`), and the board is the source of truth.
Every number below is the output of a versioned command. The denominator and the reason of each
exclusion are in `golden/`.

## Repository, release and branches

| Item | Value |
|---|---|
| Release | `v0.2.2`, commit `550a257` |
| Branches | `main`, `staging`, equal |
| Commits | 3. The history was restarted on 2026-12-03, see `00-Governanca/RESET-DO-HISTORICO.md` |
| Tags | `v0.2.2` only. The older tags died with the restart |
| CI | green on `main` and on `staging` |
| Working tree | clean |

## Parity, measured on 2026-12-03 at `v0.2.2`

| Ruler | Result |
|---|---|
| `check-check` | 267 / 267 |
| `eval-check` | 297 / 297, 1 excluded (`UserModuleOverride`) |
| `cli-check` | 295 / 295, decisions 294 / 294, directed 87 / 0 |
| `liveness-check` | 27 / 27, 1 excluded |
| `help-check` | 242 / 242 |
| `limits-check` | 18 scenarios, 0 differences |
| `robust-check` | 699 cases, 671 equal, 0 different, 0 panics |
| `pcal-port` | 89 / 89 |
| `pcal-labels` | 93 / 93 |
| `pcal-ast-raw` | 89 / 89 |
| `pcal-gen` | 88 / 88 |
| `pcal-crc` | 10 / 10 |

The `CodePlexBug08` group stays out of every ruler by naming decision of the owner.
The denominator shows the exclusion.

## Performance, measured on 2026-12-03

The machine is an Apple M2 Max: 8 performance cores and 4 efficiency cores.

| Axis | Port | Jar | Ratio |
|---|---|---|---|
| CPU per run, `MCLamportMutex` | 20,35 s one thread | 19,37 s four workers | 1,05 |
| Wall, `MCLamportMutex` | 8,34 s four threads | 3,84 s twelve workers | 2,2× slower |
| Wall, `DieHard`, 252 states | 0,065 s | 0,702 s | 10,8× faster |
| Peak RSS, `MCLamportMutex` | 107 MB | 167 MB | 1,55× less |

The parallel search is part of the release. `-workers N` above one runs N threads, capped at four.
The pool gives 2,45× over the port on one thread. It does not beat the jar.

Read, in this order:

1. `12-Scope-Docs/DOSSIE-DESEMPENHO-2026-12-03.md` — what the port is, with numbers.
2. `12-Scope-Docs/CORRECAO-DESEMPENHO-2026-12-03.md` — the figures that were wrong and why.
3. `12-Scope-Docs/CENSO-DESEMPENHO.md` — 34 techniques, each with a verdict.
4. `12-Scope-Docs/ONTOLOGIA-CAMINHO-QUENTE.md` — the axiom the hot path breaks.
5. `12-Scope-Docs/V0.2.0-BUSCA-PARALELA.md` — the release note of the pool.

## Open work

| Card | State | Why it is open |
|---|---|---|
| `CD-TLARS-036` | tested | 2 acceptance criteria have no proof |
| `CD-TLARS-099` | tested | one criterion needs a speed win; the change gave −0,56% |
| `CD-TLARS-112` | doing | count the open values that enter the queue |

No ruler is red. `CD-TLARS-114` closed the `cli` ruler on 2026-12-03.

## Procedures

### Before any push

Run the four commands the CI runs, in this order, and stop on the first failure:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run --release -q -p xtask -- pcal-port
```

The CI runs on a runner with fewer cores than this machine. A test that reads the core count must
compare against the count it reads, never against a constant. Two tests broke the CI on 2026-12-03 for
this reason (`CD-TLARS-115`).

### Before any release

1. Run every ruler that the release touches.
2. Refresh the domain map and its index (`AGENTS.md` 10.1).
3. Tag `vX.Y.Z`, and write the release note in `12-Scope-Docs/`.
4. Delete the branch and keep a tag (`AGENTS.md` 3.1).

### After a ruler goes red

1. Reproduce one case with the ruler's own arguments, never with invented flags.
2. Name the file and the line that differ, on both sides.
3. Fix the port, or regenerate the golden from the pinned jar with a written reason.
4. Never mark a criterion met without the command and its output.

## Rules that cost time to learn

| Rule | Where it lives |
|---|---|
| A branch that is not active work is a tag | `AGENTS.md` 3.1 |
| A release refreshes the domain map and its index | `AGENTS.md` 10.1 |
| Agent text is ASD-STE100 English, 20 words a sentence | `AGENTS.md` 11 |
| The reference build is the PGO build, not `cargo build --release` | `12-Scope-Docs/CD-TLARS-093-build.md` |
| A golden must come from the pinned jar, in the mode the ruler compares | `12-Scope-Docs/CORRECAO-DESEMPENHO-2026-12-03.md` |
