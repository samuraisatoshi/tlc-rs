# Project Status and Verification Runbook

# Project Status (`v0.10.1` release preparation)

`tlc-rs` ships one unified binary (`tlc-rs`) that enables `flat-jit`, exact `BigRational` arithmetic, ontology export, machine-closure checks, and static auditing by default.
Classic TLC `1.8.0` parity stays active when `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` and `TLCRS_ENGINE=interp` are set.
Domain crates (`tla-intern` through `tla-pcal`) and `xtask` keep zero external crates.

## 1. Current Branch Heads

| Branch / Tag | Commit | State |
| :--- | :--- | :--- |
| `main` (`v0.9.1`) | `140c07d` | Previous released unified binary |
| `next` (`v0.10.1`) | `27269a5` | All Wave 4 Tracks (`4A`–`4F`) merged |

## 2. Wave 4 Progress on `next`

See [`../01-Architecture/RFC-V010-WAVE4.md`](../01-Architecture/RFC-V010-WAVE4.md), [`../02-Verification/BEYOND-TLC-SCORECARD.md`](../02-Verification/BEYOND-TLC-SCORECARD.md), and [`RELEASE-NOTES-v0.10.1.md`](RELEASE-NOTES-v0.10.1.md).

| Track | PR | Scope | State |
| :--- | :---: | :--- | :--- |
| `4A` | `#227` | Vacuity checks (`--tlcrs-check-vacuity`) | Merged (`a432af0`) |
| `4B` | `#228` | Temporal soundness (`1B+`, `1C+`, `2A+`) | Merged (`15d7321`) |
| `4C` | `#229` | Semantic TLA+ to Lean 4 translation (`--tlcrs-ontology-lean`) | Merged (`e1799cf`) |
| `4D` | `#231` | Inductive checker, SMT-LIB2 export, `DRAT`/`LRAT` certificates (`--tlcrs-inductive`, `--tlcrs-proof-cert`) | Merged (`b6274eb`) |
| `4E` | `#232` | `\EE` liveness witnesses, CEGIS synthesis, sound `VIEW`, `2C+` coset-quotient symmetry liveness | Merged (`0f573d0`) |
| `4F` | `#233` | Hybrid `BMC`/k-induction/`IC3-PDR`/DBM (`--tlcrs-engine=symbolic`), `2B+` `flat-jit` `\cdot`, nested `1A+` reorder | Merged (`27269a5`) |

## 3. Verification Gates (`v0.10.1`)

| Gate / Ruler | Measured Result | Notes |
| :--- | :--- | :--- |
| `governance-check.py` | `GOVERNANCE_CHECK_OK (0 violations)` | `LOC <= 540`, `0` comments, `0` core deps, `#![forbid(unsafe_code)]` |
| `spock check --no-cache formal/spock/` | `234 / 234` passed | Includes `ext_wave4f_symbolic_engine.spock` |
| `formal/tla/*.cfg` (`tlc-rs`) | `54 / 54` (`ok=17`, `bug=37`) | Includes `Wave4FSymbolicEngine.tla` |
| `xtask eval-check` | `61` matched, `0` changed | Golden parity manifest |
| `xtask check-check` | `1` matched, `0` changed | Golden parity manifest |
| `xtask cli-check` | `98 / 98` directed, `10 / 10` help | Uses sealed `golden/help-seals.tsv` |
| `xtask liveness-check` | `104 / 104` equal, `0` different | Differential vs TLC `1.8.0` |
| `xtask tlc18-check` | `22` equal, `4` known, `0` changed | `0` new, `0` stale |
| `xtask help-check` | `413 / 413` requests | `0` problems |
| `xtask stress-check` | `8 / 8` passed | Multi-worker and symmetry stress |
| `xtask soundness-check` | `15 / 15` | Soundness gate |
| `xtask critical-check` | `33 / 33` | Safety-critical corpus |
| `verify-beyond-tlc.py` | `10 / 10` (`lean=0`) | `1A`, `1C`, `2B` ran on `flat-jit` |
| `beyond-tlc-scorecard.py` | `10 / 10` (`lean exit 0`) | Head-to-head vs TLC `1.8.0` |
| `examples-parity.py` (`245` specs, `60s`) | `244/245` classic, `242/245` unified | `0` semantic mismatches; `3` `60s` timeouts |

## 4. Verification Runbooks

### 4.1 Pre-RC Full Gate

Run the automated release gate script before cutting a Release Candidate:

```sh
scripts/pre-rc-gate.sh
```

### 4.2 Tier 1 Pre-Push Gate

Run these commands without Java or `.refs/`:

```sh
python3 scripts/governance-check.py --base next
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
spock check --no-cache formal/spock/
```

### 4.3 Tier 2 Oracle Gate

Run each differential ruler against the pinned oracle jars:

```sh
./target/release/xtask fetch-oracle
./target/release/xtask eval-check
./target/release/xtask check-check
./target/release/xtask cli-check --binary target/release/tlc-rs --work .oracle-out/cli-run
./target/release/xtask liveness-check --jar .refs/tla2tools-1.8.0.jar --binary target/release/tlc-rs --work .oracle-out/live-run
./target/release/xtask tlc18-check --binary target/release/tlc-rs --work .oracle-out/tlc18-run
./target/release/xtask help-check --binary target/release/tlc-rs --work .oracle-out/help-run
./target/release/xtask stress-check --jar .refs/tla2tools-1.8.0.jar --binary target/release/tlc-rs --work .oracle-out/stress-run --skip-fetch 1
```

