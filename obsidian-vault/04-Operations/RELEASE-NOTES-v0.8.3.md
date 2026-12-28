---
project: tlc-rs
title: tlc-rs v0.8.3 Release Notes
updated: "2026-12-28"
version: v0.8.3
---
# `tlc-rs v0.8.3` — Safety-Critical Validation Corpus, Multi-Hop `1A` Scheduling, and Refined Assurance Seals

`tlc-rs v0.8.3` adds a three-domain safety-critical validation corpus with an automated cross-engine mutation ruler (`xtask critical-check`).
This patch also fixes Track `1A` multi-hop primed scheduling inside disjuncts (`#210`) and refines assurance seal metadata (`#211`).
The core `tlc-rs` artifact remains at zero external crates (`Cargo.lock` `source = ` count `0`).
Default CLI runs without opt-in flags preserve `100%` classic `tlc2.TLC` behavior and `TLC 1.8.0` parity.

## 1. Changes Since `v0.8.2`

| PR | Area | Change |
| :---: | :--- | :--- |
| `#209` | Corpus / Oracle | Add `corpus/safety-critical/` (`orbital-booster`, `fsd-aeb`, `icu-life-support`, `1,003`–`1,426` distinct states without symmetry, `7` mutants each) and `xtask critical-check` (`33 / 33`) wired into `oracle.yml` and `scripts/pre-rc-gate.sh`. |
| `#212` | Track `1A` / Seals | Add `safe_guard_drain` and `pick_unblocking_guard` fallback for multi-hop primed def-use chains inside disjuncts (`Closes #210`). Report `tier=bounded_safety_witness` for `\EE`, `"3b_big_rational"` for `tlc-rs-ext`, and `--tlcrs-audit-strict` in `ASSURANCE` / JSON seals (`Closes #211`). |

## 2. Verification Summary

1. Formal Spock models (`formal/spock/`): `186 / 186` passed (`0` failed).
2. Safety-critical mutation ruler (`xtask critical-check`): `CRITICAL_CHECK_OK 33/33`.
3. Adversarial soundness ruler (`xtask soundness-check`): `SOUNDNESS_CHECK_OK 15/15`.
4. Beyond-TLC runnable suite (`examples/10-beyond-tlc/verify-beyond-tlc.py`): `BEYOND_TLC_EXAMPLES_OK 10/10`.
5. Official `tlaplus/Examples` community suite (`245` specs vs `TLC 1.8.0`): `tlc-rs-jit` `245 / 245`, `tlc-rs` vs `tlc-rs-jit` `245 / 245`, `BRAF` verified solo (`128,581` gen / `3,316` dist, `exit 0`).
6. Official PlusCal community rulers: `pcal-port 89/89`, `pcal-labels 93/93`, `pcal-ast-raw 89/89`, `pcal-gen 88/88`, `pcal-crc 10/10`.
7. Governance check (`scripts/governance-check.py --base next`): `GOVERNANCE_CHECK_OK (0 violations)`.

## 3. Release Artifacts

`release.yml` builds, smoke-checks, checksums, and attaches four multi-platform binaries:

| Binary | Workspace | External Crates | Role |
| :--- | :--- | :---: | :--- |
| `tlc-rs` | core | `0` | Classic `TLC 1.8.0` parity checker, `CoreI128Exact`, native `CdclOracle`, `7` MCP tools, sealed LLM guides |
| `tlc-rs-jit` | `jit/` | Isolated | Cranelift `flat-jit` CPU engine and opt-in Apple Silicon Metal |
| `tlc-rs-ext` | `ext/` | Isolated | Arbitrary-precision exact `Reals` via `num-bigint` / `num-rational` |
| `tlc-rs-ontology` | `ontology/` | Isolated | RDF Turtle ontology export via `oxrdf` / `oxttl` and Lean 4 skeletons |

## 4. Install `v0.8.3`

### Homebrew (macOS and Linux)

```sh
brew upgrade tlc-rs
```

### Shell Installer (macOS and Linux)

```sh
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/download/v0.8.3/install.sh \
  | sh -s -- --version v0.8.3
```

### Optional `tlc-rs-ext` and `tlc-rs-ontology` Archives

```sh
TAG="v0.8.3"
TARGET="x86_64-unknown-linux-gnu"   # or aarch64-apple-darwin, x86_64-apple-darwin, aarch64-unknown-linux-gnu
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/tlc-rs-ext-${TAG}-${TARGET}.tar.gz"
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/tlc-rs-ontology-${TAG}-${TARGET}.tar.gz"
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/SHA256SUMS.txt"
sha256sum -c --ignore-missing SHA256SUMS.txt
```

### Windows PowerShell

```powershell
$Tag = "v0.8.3"
$Zip = "tlc-rs-$Tag-x86_64-pc-windows-msvc.zip"
$Base = "https://github.com/samuraisatoshi/tlc-rs/releases/download/$Tag"
curl.exe -fsSLO "$Base/$Zip"
curl.exe -fsSLO "$Base/SHA256SUMS.txt"
$Expected = (Select-String -Path .\SHA256SUMS.txt -Pattern ([regex]::Escape($Zip))).Line.Split()[0].ToLower()
$Actual = (Get-FileHash -Algorithm SHA256 .\$Zip).Hash.ToLower()
if ($Actual -ne $Expected) { throw "SHA-256 mismatch" }
Expand-Archive -Force .\$Zip -DestinationPath .
.\tlc-rs-v0.8.3-x86_64-pc-windows-msvc\tlc-rs.exe --version
```

