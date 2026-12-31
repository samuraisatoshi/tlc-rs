# `tlc-rs v0.10.1` — Soundness, Parity, Performance, and Governance Hardening

`tlc-rs v0.10.1` resolves all four post-`v0.10.0` issues (`#239`–`#242`) and hardens release governance to prevent recurrence.
Core domain crates (`tla-intern`..`tla-pcal` and `xtask`) stay at zero external dependencies.

## 1. Fixes Since `v0.10.0`

| Issue | Severity | Area | Root Cause and Fix |
| :---: | :---: | :--- | :--- |
| `#239` | **P0** | `\EE` + `VIEW` Soundness | `check_view_soundness` checked only `\EE`-referenced variables and missed state variables used by `Next` (`phase`). Extracted `tla-check/src/checker/liveness/te_view.rs` to require identity var/tuple `VIEW` coverage of all BFS/fairness spec clauses (`init_preds`, `next_pred`, `actions`, `model_constraints`, `action_constraints`, `temporals`, `next_subscript`) plus `\EE` variables, failing closed with `exit 255` (`unsound VIEW`) on any dropped variable or lossy expression. |
| `#240` | **P1** | `PROPERTY` Parity | `process_config_props` unwrapped `LABEL_KIND` (diverging from `SpecProcessor.java:1503-1518`), turning `lbl :: FALSE` into `exit 151`. Removed `LABEL_KIND` unwrapping so `lbl :: FALSE` exits `13` (`violated by the initial state`) and `L :: [](x = 1)` routes to `implied_temporals`. |
| `#241` | **P1** | Default-Mode Performance | `INSTANCE` contexts hit repeated wasted AST walks (`58%` of CPU in `TLCSailfish1`) because `collect_conjunct_deps` bailouts were not cached per symbolic context. Added `Context::sym_hash` and a `1024`-slot lock-free-borrow TLS reorder cache (`conjunct_reorder_cache.rs`), keeping `bail_value = true` at compile time for formal parameters (`ParamDom(S)`) while passing `bail_value = false` on runtime cache queries so non-reorderable `INSTANCE` bailouts never re-walk the AST per state. |
| `#242` | **P2** | FuzzTLA Parity & `\EE` Docs | Added non-recursive parameterized op inlining (`FalseOperator` `10/10` exact parity) and `OPCODE_BF` empty-domain tautology check (`EmptyForall` `2/2` exact parity) in `process_config_props`. Refused compile-time folding of module-level `RECURSIVE` operators and collection-building recursive `LET` in `tla-eval/src/flat/fold_runtime.rs` (`SplitBound` `v4`/`v5` no longer time out while scalar `LET RECURSIVE` continues to fold). Expanded `\EE` liveness regression suite (`wave4_ee_liveness_view_sym.rs`) and added `fuzztla_parity_regressions.rs`. |

## 2. Performance A/B Measurements (`-workers 4`, Release)

| Model (`tlaplus/Examples`) | Distinct States | `v0.10.0` Default | `v0.10.1` Default | `v0.10.1` `--tlcrs-ext=off` | Ratio (`default / ext=off`) |
| :--- | :---: | :---: | :---: | :---: | :---: |
| `dag-consensus/TLCSailfish1` | `109,604` | `19.97s` (`3.36x`) / `31.14s` | **`8.39s`** | `9.77s` | **`0.86x`** |
| `NanoBlockchain/MCNanoSmall` | `3,003` | — | **`0.04s`** | `0.04s` | **`1.02x`** |
| `NanoBlockchain/MCNanoMedium` | `530,587` | `10.08s` (`3.46x`) | **`3.35s`** | `4.32s` | **`0.77x`** |

## 3. FuzzTLA Targeted Slice (`129` Specs, `tla2tools 1.8.0`)

- Remaining mismatches dropped from **`49`** to **`27`** (`0` panics, `0` false greens).
- Fixed: `tlc-028` (`repro`, `v3`), `everystate-013` (`repro`, `v3`), `tlx-021` (`repro`, `v3`), `LabeledBox` (`repro`, `v1`), `FalseOperator` (`10/10`), `EmptyForall` (`2/2`), `SplitBound` (`v4`, `v5`).
- `14` diffs are post-BFS `implied_temporals` evaluation vs Java `TableauLiveChecker` incremental `addNextState` (`10` `JAR=12` vs `11`, `2` `JAR=12` vs `75/76`, `2` `JAR=12` vs `13`).
- `6` `ForallThenError` (`manyan-035-*`) diffs are Java `StackOverflowError` (`255`), which `tlc-rs` does not emulate (`PARITY-AND-EQUIVALENCE.md §2.1`).
- `2` `PrimedCtorEnabled` (`manyan-026-*`) diffs are `JAR=75` vs `tlc-rs=12`.
- `2` `SubsetBound` (`manyan-029-v6/v8`) specs time out in `tlc-rs`.
- `2` `SplitBound` (`tlx-016-repro/v2`) specs time out in Java (`tlc-rs` exits `0` / `75`).
- `1` `BoxFairConj` (`TLC/tlc-023-repro`) matches classic `255` and is an intentional Wave `4B` extension (`exit 0`) in default mode.

## 4. Verification Summary (`v0.10.1`)

1. `scripts/pre-rc-gate.sh --skip-gh --skip-examples`: **`PRE_RC_GATE_OK`** (`0` governance violations, `DOC_VERSION_FRESHNESS_OK`).
2. Formal `tlc-rs` TLA+ models (`formal/tla/*.cfg`): **`FORMAL_TLA_OK 57/57`** (`ok=18`, `bug=39`).
3. Formal Spock models (`spock check --no-cache formal/spock/`): **`240/240`** passed (`0` failed).
4. Differential and adversarial rulers: `CRITICAL_CHECK_OK 33/33`, `SOUNDNESS_CHECK_OK 15/15`, `BEYOND_TLC_EXAMPLES_OK 10/10`, `liveness-check 104/104`, `tlc18-check` (`equal 22`, `known 4`, `changed 0`), `help-check 413/413`.
5. Official `tlaplus/Examples` parity (`scripts/examples-parity.py`, `245` paired specs, `timeout=60s`, `jobs=4`):
   - `0` verdict, exit, state-count, or depth mismatches across all `245` specs.
   - `tlc-rs` classic vs TLC `1.8.0`: **`244/245`** OK (`1` timeout: `BufferedRandomAccessFile`; `213.59s` vs `427.52s`, **`2.00x`** agg, **`12.26x`** med).
   - `tlc-rs` unified vs TLC `1.8.0`: **`243/245`** OK (`2` timeouts: `BufferedRandomAccessFile`, `APbcastFolklore`; `244.03s` vs `427.52s`, **`1.75x`** agg, **`11.15x`** med).
   - `dag-consensus/TLCSailfish1` passed in both modes (`39.72s` unified, `39.08s` classic, `42.48s` TLC `1.8.0`; `109,604` states exact).
6. Tier 1 and supply-chain checks: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked`, and `cargo deny --all-features --locked check` passed.

## 5. Governance Hardening

1. **Formal Models Added**: `formal/tla/EEViewSoundness.tla` (`Ok` `exit 0`, `BugDropNextVar` `exit 12`, `BugLossyExpr` `exit 12`), `formal/spock/ext_ee_view_soundness.spock`, and `formal/spock/ext_instance_reorder_cache.spock`.
2. **`scripts/pre-rc-gate.sh` Hardened (`8` Gates)**:
   - Gate `1`: blocks RC on `soundness` label or `Soundness:` / `Regression:` titles.
   - Gate `2b`: checks version alignment across `README*.md`, `wiki/10-*`, `CLI-REFERENCE.md`, `DECLARED-LIMITS.md`, and `PARITY-AND-EQUIVALENCE.md`.
   - Gate `4b`: runs every `formal/tla/*.cfg` dogfood specification (`*Ok*.cfg` exit `0`, `*Bug*.cfg` non-zero).
   - Gate `6b`: runs default-versus-classic A/B performance guard (`MCNanoSmall`, `TLCSailfish1`, `-workers 4`).
3. **`AGENTS.md` Section 7**: added rules `15`–`19` locking formal dogfood, perf guard, coupled `VIEW` adversarial matrices, individual timeout isolation, and doc-version freshness.

## 6. Install `v0.10.1`

### Homebrew (macOS and Linux)

```sh
brew upgrade tlc-rs
```

### Shell Installer (macOS and Linux)

```sh
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/download/v0.10.1/install.sh \
  | sh -s -- --version v0.10.1
```

### Windows PowerShell

```powershell
$Tag = "v0.10.1"
$Zip = "tlc-rs-$Tag-x86_64-pc-windows-msvc.zip"
$Base = "https://github.com/samuraisatoshi/tlc-rs/releases/download/$Tag"
curl.exe -fsSLO "$Base/$Zip"
curl.exe -fsSLO "$Base/SHA256SUMS.txt"
$Expected = (Select-String -Path .\SHA256SUMS.txt -Pattern ([regex]::Escape($Zip))).Line.Split()[0].ToLower()
$Actual = (Get-FileHash -Algorithm SHA256 .\$Zip).Hash.ToLower()
if ($Actual -ne $Expected) { throw "SHA-256 mismatch" }
Expand-Archive -Force .\$Zip -DestinationPath .
.\tlc-rs-v0.10.1-x86_64-pc-windows-msvc\tlc-rs.exe --version
```

