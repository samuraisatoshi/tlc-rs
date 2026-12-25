---
title: tlc-rs v0.7.0 Release Notes
project: tlc-rs
version: v0.7.0
updated: 2026-12-25
---

# `tlc-rs v0.7.0` — Beyond-TLC Wave 2, Single `TLC 1.8.0` Oracle, and `245 / 245` Examples Parity

`tlc-rs v0.7.0` delivers Beyond-TLC Wave 2 extensions, exact discrete domain compaction, and static pre-proof auditing.
It also normalizes all differential rulers onto the frozen `TLC 1.8.0` oracle (`oracle-tlc18-8650790`).
The core `tlc-rs` artifact stays at zero external crates.
Default CLI runs without opt-in flags preserve `100%` classic `tlc2.TLC` behavior.

## 1. Beyond-TLC Wave 2 (`--tlcrs-ext`, `--tlcrs-audit`)

| Wave | PR | Capability | Independent Verification |
| :--- | :---: | :--- | :--- |
| `2A` | `#154` | `-+->` (*while-plus*) under `--tlcrs-ext` | Brute-force finite-lasso prefix oracle (`80` random graphs) |
| `2B` | `#155` | `\cdot` and `ENABLED Next^+ /\ P` under `--tlcrs-ext` | Boolean relation-matrix and Warshall/Floyd oracle |
| `2C` | `#160` | Sound `SYMMETRY` liveness (Emerson–Sistla) and `OrdinalSymmetry` under `--tlcrs-ext` | Unsymmetrized differential oracle (including $S_3$) |
| `2D` | `#161` | Exact discrete domain compaction (`tla-layout` + `Conv::SparseInt` + `jit/`) | Metamorphic parity (`0` fallbacks) and A/B benchmark (`1.99x–2.73x`) |
| `2E` | `#158` | Static pre-proof spec auditor (`--tlcrs-audit` + MCP `tlcrs_spec_audit`) | Synthetic defect corpus (`4` finding codes, `5W2H` + `tlcrs.trace.v1`) |

The Hillel Wayne Beyond-TLC challenge score rises from `4 / 10` to `7 / 10`.

## 2. Frozen `TLC 1.8.0` Single-Oracle Normalization (`#163`–`#168`)

1. **Immutable mirror (`#163`)**: Pins `TLC 1.8.0` (`rev 8650790`, `4,515,162 B`, SHA-256 `146093074e502bcb04763af8c32bb70d29f7ce7bc1a0f1107b139725385dcf89`).
2. **Checked state level (`#164`, fixes `#156`)**: Propagates `CHECKED_LEVEL` and `LevelGuard` across all checker modes.
3. **`LazyValue` cache and `ALIAS` (`#165`, fixes `#112`)**: Aligns `(s0, s1, control)` caching with `TLC 1.8.0` and adds `.cfg` `ALIAS`.
4. **Primary oracle promotion (`#166`)**: Promotes frozen `TLC 1.8.0` across `xtask`, `golden/`, CI, scripts, and docs.
5. **Differential stress suite (`#167`)**: Adds `xtask stress-check` (`8 / 8` cases) and fixes a debug-mode `DFID` `check_fps` overflow panic.
6. **Tamper-evident Gate 5 ledgers (`#168`)**: Adds four SHA-256 `known-tlc18` ledgers so all seven Gate 5 rulers exit `0`.

## 3. Official Examples Parity Fixes (`#169`–`#171`)

1. **Flat witness multiplicity (`#169`)**: Fixes `2PCwithBTM` (`5,841` generated, `1,245` distinct, depth `15`) across `flat-interp`, `flat-jit`, and `flat-metal`.
2. **Action-position short-circuit fix (`#169`)**: Adds `is_action_branch_free` in `eval_compiled_predicate` to match `TLC 1.8.0` on branching guards.
3. **Monolith module extraction (`#170`)**: Extracts top-level sibling modules from multi-module `.tla` files (`BufferedRandomAccessFile`: `128,581` generated, `3,316` distinct, depth `10`).
4. **Gate 6 timeout margin (`#171`)**: Raises default `EXAMPLES_TIMEOUT` in `scripts/pre-rc-gate.sh` to `60s`.

## 4. Governance and Hygiene (`#102`, `#153`)

1. **Isolated workspaces (`#153`)**: Approves `AGENTS.md` §3 rules for `jit/`, `ontology/`, and `ext/` with zero core dependencies.
2. **Hardened auto-triage (`#102`)**: Adds loop-safe GitHub issue and PR triage workflow.
3. **File size ceiling (`#153`)**: Splits `tla-eval/src/tool/init.rs` under `540` LOC.

## 5. Contributors and Acknowledgments

Thank you to **Staszek Paśko ([`@p88h`](https://github.com/p88h))** for triage, reproduction reports, and cluster re-validations in `v0.7.0`, including `#112` and `#156`.
See [`../../CONTRIBUTORS.md`](../../CONTRIBUTORS.md) for the full contributor ledger.

## 6. Verification Gates

| Gate / Ruler | Result |
| :--- | :--- |
| `spock check --no-cache formal/spock/` | `152 / 152` passed |
| `xtask eval-check` | `236 / 297` equal + `1` excluded + `61` SHA-256 `known-tlc18` (`0` changed/new/stale) |
| `xtask check-check` | `267 / 268` equal + `1` SHA-256 `known-tlc18` (`TLCGetNamedUndefined`, exit `151`) |
| `xtask cli-check` | `corpus 254 / 295` + `41` `known-tlc18`, `ASB 294 / 295` + `1` nondeterministic, directed `98 / 0`, help `10 / 10` |
| `xtask liveness-check` (`-fp 0,3,12,46`) | `104 / 104` equal (`0` diff, `0` excluded) |
| `xtask tlc18-check` | `equal 22 \| known 4 \| changed 0 \| new 0 \| stale 0` |
| `xtask help-check` | `341 / 341` checked (`0` problems) |
| `xtask stress-check` | `8 / 8` cases + `clean-fetch-oracle` (`4,515,162 B`, pinned SHA-256) |
| `scripts/examples-parity.py` (`245` specs) | `tlc-rs` vs `tlc-rs-jit` **`245 / 245`**; `BRAF` solo verified `exit=0` (`128,581` / `3,316`); wall (`139` searched): `TLC18=274.28s`, `rs=130.38s` (`2.10x` agg, `22.47x` med), `jit=136.45s` (`2.01x` agg, `6.16x` med) |
| Core supply chain | `0` external crates in `Cargo.lock` |

## 7. Install `v0.7.0`

### Homebrew (macOS and Linux)

```sh
brew upgrade tlc-rs
```

### Shell Installer (macOS and Linux)

```sh
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/download/v0.7.0/install.sh \
  | sh -s -- --version v0.7.0
```

### Windows PowerShell

```powershell
$Tag = "v0.7.0"
$Zip = "tlc-rs-$Tag-x86_64-pc-windows-msvc.zip"
$Base = "https://github.com/samuraisatoshi/tlc-rs/releases/download/$Tag"
curl.exe -fsSLO "$Base/$Zip"
curl.exe -fsSLO "$Base/SHA256SUMS.txt"
$Expected = (Select-String -Path .\SHA256SUMS.txt -Pattern ([regex]::Escape($Zip))).Line.Split()[0].ToLower()
$Actual = (Get-FileHash -Algorithm SHA256 .\$Zip).Hash.ToLower()
if ($Actual -ne $Expected) { throw "SHA-256 mismatch" }
Expand-Archive -Force .\$Zip -DestinationPath .
.\tlc-rs-v0.7.0-x86_64-pc-windows-msvc\tlc-rs.exe --version
```
