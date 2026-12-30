# tlc-rs v0.9.1 Release Notes

---
project: tlc-rs
title: tlc-rs v0.9.1 Release Notes
updated: "2026-12-29"
version: v0.9.1
---
# `tlc-rs v0.9.1` — Stabilization, Correctness, and Multi-Core Performance

`tlc-rs v0.9.1` stabilizes the unified single binary shipped in `v0.9.0`.
This release fixes all `11` reported `v0.9.0` issues plus external performance regressions `#220` and `#221`.
Core domain crates (`tla-intern`..`tla-pcal` and `xtask`) stay at zero external crates.
Pass `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` with `TLCRS_ENGINE=interp` for classic **Java TLC `1.8.0`** parity.

## 1. Changes Since `v0.9.0`

| Ref | Area | Change |
| :---: | :--- | :--- |
| `#223` | `SYMMETRY` / Flat | Gate `SYMMETRY` safety liveness cleanly, cap orbit buckets (`MAX_RAW_STEPS`), and bound `flat-jit` compilation budget. |
| `#223` | `Reals` / Values | Add `Reals` decimal literals in extended mode and scope `BigRational` promotion strictly to `Reals` modules. |
| `#223` | `SetOfFcns` | Fix empty-codomain equality and infinite-domain empty-range sets (`[STRING -> {}]`, `[Nat -> {}]`, `[Int -> {}]`). |
| `#223` | Liveness / Eval | Fix lazy tableau short-circuiting, abort liveness on prior errors, unwrap `LET`/`LABEL` in `UNCHANGED` and `[][A]_v`. |
| `#223` | `\EE` / `-+->` | Allow positive-polarity `Spec => \EE ...` and lock `-+->` semantics to *Specifying Systems* §10.7 and §16.2.4. |
| `#223` | Libraries / UX | Add `-I`, `--lib`, `-DTLA-Library=`, and `TLA_LIBRARY` module paths; keep `stderr` clean under `-tool` and `-nowarning`. |
| `#220` | Conjunct Reorder | Compute `later_defs`, track prime level on lazy values, guard `INSTANCE` aliasing, and raise `MAX_WALK_DEPTH` to `64`. |
| `#221` | Concurrency / Eval | Serve `tla_intern::text_of` from the lock-free thread-local cache and classify `TLCGet`/`TLCSet` keys without heap allocation. |

## 2. Local Performance Verification (`#220` and `#221`)

All measurements ran on the same Apple Silicon host (`10` cores) with `./target/release/tlc-rs`.

### Issue `#220` (`313,601` generated, `34,000` distinct states, `exit 0`)

| Spec | Workers | Before (default) | After (default) | `--tlcrs-ext=off` | After / `ext=off` |
| :--- | :---: | :---: | :---: | :---: | :---: |
| `BaseSpec.tla` | `1` | `1.53s` | `0.76s` | `0.75s` | `1.01x` (`0.99x` CPU) |
| `MCRepro.tla` (`INSTANCE`) | `1` | `2.18s` | `0.99s` | `1.00s` | `0.99x` |
| `MCRepro.tla` (`INSTANCE`) | `4` | `0.71s` | `0.26s` | `0.30s` | `0.87x` |

### Issue `#221` (`LevelBoundRepro`, `6,730,081` generated, `961,440` distinct states, `exit 0`)

| Workers | Wall (`real`) | CPU (`user`) | Kernel (`sys`) |
| :---: | :---: | :---: | :---: |
| `1` | `1.75s` | `1.73s` | `0.01s` |
| `4` | `0.63s` | `2.43s` | `0.01s` |
| `8` | `0.67s` | `2.58s` | `0.01s` |
| `10` | `0.77s` | `2.94s` | `0.02s` |

## 3. Verification Summary

1. Formal `tlc-rs` TLA+ models (`formal/tla/*.cfg`): **`31 / 31`** passed (`11` `Ok` exit `0`, `20` `Bug` exit `12`).
2. Safety-critical mutation ruler (`xtask critical-check`, zero flags): **`CRITICAL_CHECK_OK 33/33`**.
3. Adversarial soundness ruler (`xtask soundness-check`): **`SOUNDNESS_CHECK_OK 15/15`**.
4. Beyond-TLC runnable suite (`examples/10-beyond-tlc/verify-beyond-tlc.py`): **`BEYOND_TLC_EXAMPLES_OK 10/10`** (`lean=0`).
5. Beyond-TLC scorecard (`scripts/beyond-tlc-scorecard.py`): **`BEYOND_TLC_SCORECARD_OK 10/10`** (`lean exit 0`).
6. Oracle (Tier 2) differential rulers: `eval-check` (`61` matched), `check-check` (`268` compared, `1` matched), `cli-check --only usage` (`98` equal, `0` different), `liveness-check` (`104 / 104`).
7. Workspace tests and quality: `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` (`tla-cli --lib` `210/210`, `68/68` CLI integration binaries, `xtask`, adapters), `cargo deny` (`advisories ok, bans ok, licenses ok, sources ok`).
8. Governance: `GOVERNANCE_CHECK_OK (0 violations)`, `Cargo.lock` changed only the `18` workspace crates (`0.9.0 -> 0.9.1`).

## 4. Known Scope Boundaries

- External `tlabench` models (`MCbtree`, `MCBakery`, `MCBinarySearch`, `EWD998PCal`, `MCDistributedReplicatedLog`) need verification inside the external `tlabench` repository.
- The `RealTime` module and monotonic data types remain out of scope for `v0.9.1`.

## 5. Install `v0.9.1`

### Homebrew (macOS and Linux)

```sh
brew upgrade tlc-rs
```

### Shell Installer (macOS and Linux)

```sh
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/download/v0.9.1/install.sh \
  | sh -s -- --version v0.9.1
```

### Windows PowerShell

```powershell
$Tag = "v0.9.1"
$Zip = "tlc-rs-$Tag-x86_64-pc-windows-msvc.zip"
$Base = "https://github.com/samuraisatoshi/tlc-rs/releases/download/$Tag"
curl.exe -fsSLO "$Base/$Zip"
curl.exe -fsSLO "$Base/SHA256SUMS.txt"
$Expected = (Select-String -Path .\SHA256SUMS.txt -Pattern ([regex]::Escape($Zip))).Line.Split()[0].ToLower()
$Actual = (Get-FileHash -Algorithm SHA256 .\$Zip).Hash.ToLower()
if ($Actual -ne $Expected) { throw "SHA-256 mismatch" }
Expand-Archive -Force .\$Zip -DestinationPath .
.\tlc-rs-v0.9.1-x86_64-pc-windows-msvc\tlc-rs.exe --version
```
