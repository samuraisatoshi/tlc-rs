# tlc-rs v0.10.0 Release Notes

# `tlc-rs v0.10.0` — Beyond-TLC Wave 4: Vacuity, Temporal Soundness, Lean 4, Inductive, and Symbolic Engine

`tlc-rs v0.10.0` delivers all six Wave 4 tracks (`4A`–`4F`) in the unified single binary.
Core domain crates (`tla-intern`..`tla-pcal` and `xtask`) stay at zero external crates.
Pass `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` with `TLCRS_ENGINE=interp` for classic **Java TLC `1.8.0`** parity.

## 1. Changes Since `v0.9.1`

| PR | Track | Area | Change |
| :---: | :---: | :--- | :--- |
| `#227` | `4A` | Vacuity (`2E+`) | Add runtime semantic vacuity checker (`--tlcrs-check-vacuity[=warn\|strict\|off]`, `TLCRS_CHECK_VACUITY`) detecting vacuous invariant antecedents, leadsto antecedents, and never-enabled fairness actions. |
| `#228` | `4B` | Temporal Soundness (`1B+`, `1C+`, `2A+`) | Add deletion-based causal MUS diagnostics (`<= 32` conjuncts), general `P` in `P => [][A]_v` and `<><<A>>_v`, and modular Abadi-Lamport assume-guarantee discharge rejecting circular liveness. |
| `#229` | `4C` | Lean 4 Export (`3C+`) | Upgrade `--tlcrs-ontology-lean` to typed scalar semantic translation (`Int`, `Bool`, `String`) with sound Fourier-Motzkin and congruence auto-discharge (`0` `sorry`, `0` warnings on Lean `4.37.1`). |
| `#230` | Chore | Clean House | Remove superseded vault docs and obsolete artifacts under `states/`. |
| `#231` | `4D` | Inductive & Certs (`3A+`) | Add `--tlcrs-inductive`, `--tlcrs-inductive-smt`, `--tlcrs-proof-cert`, and hint-checked `LRAT`/`DRAT` proof verifiers (`0` external crates). |
| `#232` | `4E` | `\EE` Liveness & `2C+` | Add `\EE` liveness witnesses (`<>`, `[]<>`, `<>[]`, `~>`, `WF`, `SF`), CEGIS synthesis, sound var/tuple `VIEW`, and on-the-fly coset-quotient `SYMMETRY` liveness (`2C+`). |
| `#233` | `4F` | Symbolic & `flat-jit` | Add `--tlcrs-engine=symbolic`, `--tlcrs-symbolic-depth=<1..=64>`, clock-zone `DBM`, `BMC`, *k*-induction, `IC3-PDR`, `2B+` `flat-jit` `\cdot` (`depth <= 4`), nested `1A+` reorder (`\/`, `IF`, `\E`), and `cti.rs` interval-equality propagation. |

## 2. Verification Summary (`v0.10.0`)

1. Formal `tlc-rs` TLA+ models (`formal/tla/*.cfg`): **`54 / 54`** passed (`17` `Ok` exit `0`, `37` `Bug` non-zero).
2. Formal Spock models (`spock check --no-cache formal/spock/`): **`234 / 234`** passed (`0` failed).
3. Safety-critical mutation ruler (`xtask critical-check`): **`CRITICAL_CHECK_OK 33/33`**.
4. Adversarial soundness ruler (`xtask soundness-check`): **`SOUNDNESS_CHECK_OK 15/15`**.
5. Beyond-TLC runnable suite (`examples/10-beyond-tlc/verify-beyond-tlc.py`): **`BEYOND_TLC_EXAMPLES_OK 10/10`** (`lean=0`; `1A`, `1C`, `2B` ran on `flat-jit` with `0` interpreted states).
6. Beyond-TLC scorecard (`scripts/beyond-tlc-scorecard.py`): **`BEYOND_TLC_SCORECARD_OK 10/10`** (`lean exit 0`).
7. Oracle (Tier 2) differential rulers: `eval-check` (`61` matched, `0` changed), `check-check` (`1` matched, `0` changed), `cli-check` (`98` equal, `0` different, `10` agent help), `liveness-check` (`104 / 104`), `tlc18-check` (`22` equal, `4` known, `0` changed), `help-check` (`413 / 413`), `stress-check` (`8 / 8`).
8. Official `tlaplus/Examples` parity (`scripts/examples-parity.py`, `245` paired specs, `timeout=60s`, `jobs=4`):
   - `0` verdict, exit, state-count, or depth mismatches across all `245` specs.
   - `tlc-rs` classic vs TLC `1.8.0`: **`244 / 245`** OK (`1` timeout: `BufferedRandomAccessFile`, `214.25s` vs `415.01s`, **`1.94x`** agg, **`12.02x`** median).
   - `tlc-rs` unified vs TLC `1.8.0`: **`242 / 245`** OK (`3` `60s` timeouts: `BufferedRandomAccessFile`, plus `APbcastFolklore` and `TLCSailfish1` where default-on `--tlcrs-check-machine-closure` checks fairness closure on `SPECIFICATION` without `PROPERTY`; `301.66s` vs `415.01s`, **`1.38x`** agg, **`10.98x`** median).
   - Isolated check on `APbcastFolklore`: `--tlcrs-check-machine-closure=off` completed in **`18.02s`** (`exit 0`, exact match vs classic `18.46s`).
9. Tier 1 & supply-chain checks: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked`, and `cargo deny --all-features --locked check` passed.
10. Governance: `GOVERNANCE_CHECK_OK (0 violations)`; `Cargo.lock` changed only the `18` workspace crates (`+18/-18`, `0.9.1 -> 0.10.0`).
11. Open GitHub issues: **`0`**.

## 3. Declared Scope Boundaries

- Symbolic engine (`--tlcrs-engine=symbolic`): scalar LIA/bool/string formulas and timed integer clocks (`<= 8` clocks, `<= 2,048` zones, unroll depth `<= 64`). Opaque formulas fail closed with `exit 7` (`SYMBOLIC_INCONCLUSIVE`, `proof=no`).
- `2B+` `flat-jit` `\cdot`: depth `<= 4` under `--tlcrs-ext`; unsupported shapes fall back cleanly to `interp` (capped at `100,000` intermediate states).
- `3A+` temporal `\EE`: certified finite-domain safety and liveness witnesses (`<= 512` tuples, sound var/tuple `VIEW`); lossy `VIEW` and `-dfid` are refused.
- `3C+` Lean 4 export: typed scalar subset (`proof=no` static stage); compound values remain `Opaque` in the abstract skeleton.
- `TLCRS_ENGINE` environment variable behavior remains unchanged (`auto`, `interp`, `flat`, `metal`).

## 4. Install `v0.10.0`

### Homebrew (macOS and Linux)

```sh
brew upgrade tlc-rs
```

### Shell Installer (macOS and Linux)

```sh
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/download/v0.10.0/install.sh \
  | sh -s -- --version v0.10.0
```

### Windows PowerShell

```powershell
$Tag = "v0.10.0"
$Zip = "tlc-rs-$Tag-x86_64-pc-windows-msvc.zip"
$Base = "https://github.com/samuraisatoshi/tlc-rs/releases/download/$Tag"
curl.exe -fsSLO "$Base/$Zip"
curl.exe -fsSLO "$Base/SHA256SUMS.txt"
$Expected = (Select-String -Path .\SHA256SUMS.txt -Pattern ([regex]::Escape($Zip))).Line.Split()[0].ToLower()
$Actual = (Get-FileHash -Algorithm SHA256 .\$Zip).Hash.ToLower()
if ($Actual -ne $Expected) { throw "SHA-256 mismatch" }
Expand-Archive -Force .\$Zip -DestinationPath .
.\tlc-rs-v0.10.0-x86_64-pc-windows-msvc\tlc-rs.exe --version
```

