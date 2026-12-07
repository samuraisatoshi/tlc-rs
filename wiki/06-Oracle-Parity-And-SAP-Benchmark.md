# Chapter 6 — Oracle Parity Verification and Brazilian SAP Tax Benchmark

> **LLM Edition**: Read [`06-Oracle-Parity-And-SAP-Benchmark-LLM`](./06-Oracle-Parity-And-SAP-Benchmark-LLM) for deterministic parity gates, `.cfg` coverage, and statutory formulas.

Formal verification engines carry strict correctness obligations because downstream engineering decisions rely on their proofs.  
`tlc-rs` validates every subsystem against the pinned upstream Java oracle (`tla2tools.jar v1.7.4`, commit `5a47802b`).  
This chapter documents the differential parity suites, complex `.cfg` directive coverage, and the Brazilian statutory SAP S/4HANA tax benchmark.

---

## 1. Multi-Tier Differential Oracle Parity (`tla2tools.jar v1.7.4`)

`tlc-rs` compares normalized stdout, exit codes, state counts, fingerprints, and counterexample traces against `tla2tools.jar`:

| Verification Ruler | Target Subsystem | Corpus Scope | Oracle Result |
| :--- | :--- | :--- | :--- |
| `lexer-check` / `parser-check` | `tla-syntax` TLA+ lexer & parser | `382` `.tla` modules (`tlaplus-v1.7.4`) | `100%` match (`0` diffs) |
| `config-check` | `tla-syntax` `.cfg` reader | All `.cfg` files across oracle corpus | `100%` match (`0` diffs) |
| `sema-check` / `intern-check` | `tla-sema` SANY graph & intern table | Full SANY semantic corpus | `100%` match (`0` diffs) |
| `eval-check` | `tla-eval` expression & `ENABLED` engine | `297` spec/config pairs | `297 / 297` identical |
| `check-check` | `tla-check` BFS & DFID state search | `267` model-checking pairs | `267 / 267` identical |
| `cli-check` | `tlc-rs` process CLI & exit codes | `295` corpus + `87` directed + `10` help | `392 / 392` identical |
| `liveness-check` | `tla-check` temporal tableau & Tarjan SCC | `27` temporal `WF`/`SF` specifications | `27 / 27` identical |
| `pcal-*` (`5` rulers) | `tla-pcal` PlusCal AST, labels, TLA+, CRC | `93` PlusCal algorithms | `100%` match (`0` regressions) |
| `bench-check` | Community industrial TLA+ specifications | `tlaplus-examples` (`Paxos`, `Raft`, `Flash`, `EWD998`) | `139 / 139` comparable match |
| `examples/verify-oracle.sh` | End-to-end showcase & SAP tax profiles | `18` scenarios (`examples/01..09`) | `18 / 18` `BYTE-EXACT` |

---

## 2. Complex `.cfg` Directive Coverage Matrix

Every TLC `v1.7.4` configuration directive runs head-to-head against `tla2tools.jar`:

| `.cfg` Directive | Verified Capability | Stress Profile / Corpus |
| :--- | :--- | :--- |
| `INIT` / `NEXT` | Explicit state-machine transition relation | `SapPricingBr2027.cfg`, `check-check` |
| `SPECIFICATION` | Temporal formula with `[][Next]_vars` and `WF`/`SF` fairness | `SapPricingBr2027_Liveness.cfg`, `MCFlashWithMutexLive.cfg` |
| `CONSTANT Name = Value` | Integers, strings, booleans, nested sets, and model values `{w1, w2}` | `SapPricingBr2027_Symmetry.cfg`, `MultiPaxos_SMR.cfg` |
| `CONSTANT Op <- Replacement` | Operator replacement and `[Module]` scoped overrides | `SapPricingBr2027.cfg` (`RoundOp <- HalfUpRoundBps`) |
| `SYMMETRY` | Canonical orbit reduction across `Permutations(S)` | `SapPricingBr2027_Symmetry.cfg`, `MultiPaxos_SMR.cfg` |
| `VIEW` | State projection Tuple fingerprinting (`FiscalAuditView`) | `SapPricingBr2027_View.cfg` (`10,800 -> 5,400` states) |
| `CONSTRAINT` | Reachable state-space pruning predicate (`FiscalLedgerBound`) | `SapPricingBr2027.cfg`, `SapPricingBr2027_Symmetry.cfg` |
| `ACTION_CONSTRAINT` | Step-level transition filter (`MonotonicLifecycleTransition`) | `SapPricingBr2027.cfg` |
| `INVARIANT` | Multi-invariant state safety verification (`12` tax invariants) | All `7` `SapPricingBr2027*.cfg` profiles |
| `PROPERTY` | LTL tableau product + Tarjan SCC counterexample lasso | `SapPricingBr2027_Liveness.cfg`, `UnfairChannel.cfg` |
| `CHECK_DEADLOCK` | Explicit deadlock enablement (`TRUE` / `FALSE`) | `DiningPhilosophers.cfg`, `SapPricingBr2027.cfg` |

---

## 3. Brazilian Statutory Tax Benchmark (`SapPricingBr2027.tla`)

`examples/07-sap-pricing-br-2027/SapPricingBr2027.tla` stress-tests integer arithmetic, branching lifecycles, symmetry, and temporal liveness under Brazilian tax laws in force.  
The model explores **`1,440` initial order combinations** across **`37` state variables** and **`10` actions** (`15,840` transitions, `10,800` distinct states).

### 3.1 Ten Statutory Tax Rules Encoded

| # | Statutory Domain | Brazilian Legal Basis | Formal Rule Enforced in `SapPricingBr2027.tla` |
| :-: | :--- | :--- | :--- |
| `1` | **`2026` Test Year & Offset** | `LC 214/2025` Arts. 343 & 348; `STF Tema 69` | `CBS` (`0.90%`) + `IBS` (`0.10%`) offset `1:1` against `PIS` (`1.65%`) + `COFINS` (`7.60%`) net of `ICMS`/`ISS`; `IS = 0`. |
| `2` | **`2027` Federal Transition** | `EC 132/2023` Art. 126; `LC 214/2025` Arts. 344 & 414 | Extinguish `PIS`/`COFINS` (`= 0`); apply `CBS` (`8.70%`), `IBS` (`0.10%`), `IS` (`10%`), and zero `IPI` outside `ZFM` protection. |
| `3` | **Net `vBC` Tax Base** | `LC 214/2025` Art. 12 §§1–2 | Include supplier freight and `IS`; exclude unconditional discounts, `ICMS` own, `ISS`, `2026` `PIS`/`COFINS`, `ICMS-ST`, `DIFAL`, `FCP`, and `IPI`. |
| `4` | **Interstate & `FCI > 40%`** | `Res. Senado 22/1989` & `13/2012` | Apply `18%` intrastate (`SP`), `12%` (`SP->MG`), `7%` (`SP->PE`), and mandatory `4%` interstate rate on imported content `FCI > 40%`. |
| `5` | **`ICMS-ST` & `MVA Ajustada`** | `Convênio ICMS 142/2018` Cl. 11ª §1º | Compute `MVA Ajustada = ((1 + MVA) * (1 - AlqInter)) / (1 - AlqIntra) - 1` (`40%` intra -> up to `68.00%` on `4%` `FCI` to `PE`). |
| `6` | **`B2C` `DIFAL`, `FCP` & Cashback** | `EC 87/2015`; `LC 190/2022`; `EC 31/2000`; `LC 214/2025` Art. 113 | Charge `DIFAL = AlqIntra - AlqInter` + `2%` `FCP` (`PE`), zero `ICMS-ST`, zero `buyerIvaCredit`, and compute `B2C` `Cashback`. |
| `7` | **Reduced & Zero Regimes** | `EC 132/2023` Arts. 8–9; `LC 214/2025` Art. 127 & Anexo I | Enforce `0%` `CBS`/`IBS` on `Cesta Básica` (`7%` `ICMS`), `60%` reduction (`40%` factor) on essentials, and `30%` reduction (`70%` factor) on services. |
| `8` | **Export & `ZFM` Immunity** | `CF/88` Arts. 153/155/156-A; `EC 132/2023` Art. 92-B; `LC 214/2025` Arts. 79 & 439 | Zero all `10` taxes on exports; zero `ICMS`, `IPI`, `CBS`, and `IBS` on incentivized `Zona Franca de Manaus` goods shipments. |
| `9` | **`Simples Nacional` Hybrid** | `LC 123/2006`; `LC 214/2025` Arts. 41 & 47 | Cap `buyerIvaCredit` at effective DAS `CBS+IBS` (`35%` factor) for `SIMPLES_DAS_INSIDE`; allow `100%` credit for `SIMPLES_IVA_OUTSIDE`. |
| `10` | **Split Payment & `CGIBS` Refund** | `LC 214/2025` Arts. 27, 31–35, 47; `LC 227/2026`; `LC 116/2003` Art. 6º | Verify Standard Split, Simplified Split overhold + `CGIBS` refund, `50%` Credit Memo, `ISS-ST` (`5%`), and payment-conditioned `IVA` credit. |

### 3.2 Measured Head-to-Head Comparison (`tlc-rs` vs `tla2tools.jar v1.7.4`)

| Benchmark / Profile | States (`gen` / `dist`) | Exit (`rs` / `jar`) | Output Parity | `tlc-rs` | `tla2tools.jar` | Speedup |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| `SapPricingBr2027.cfg` (`12` invariants + constraints) | `15,840 / 10,800` | `0 / 0` | `BYTE-EXACT` | `0.200s` | `1.113s` | **`5.57x`** |
| `SapPricingBr2027_Liveness.cfg` (`5` `WF_vars` + `PROPERTY`) | `15,840 / 10,800` | `0 / 0` | `BYTE-EXACT` | `0.385s` | `8.936s` | **`23.20x`** |
| `SapPricingBr2027_Symmetry.cfg` (`SYMMETRY` `{w1, w2}`) | `16,560 / 10,800` | `0 / 0` | `BYTE-EXACT` | `0.196s` | `0.963s` | **`4.91x`** |
| `SapPricingBr2027_View.cfg` (`VIEW` projection) | `8,280 / 5,400` | `0 / 0` | `BYTE-EXACT` | `0.091s` | `0.812s` | **`8.97x`** |
| `SapPricingBr2027_Buggy.cfg` (`vBC` cascade bug) | `361 / 361` | `12 / 12` | `BYTE-EXACT` | `0.012s` | `0.672s` | **`56.47x`** |
| `SapPricingBr2027_BuggyCredit.cfg` (unpaid credit Art. 47) | `1,085 / 1,085` | `12 / 12` | `BYTE-EXACT` | `0.040s` | `0.743s` | **`18.44x`** |
| `SapPricingBr2027_BuggyFciSimples.cfg` (`4%` `FCI` & `Simples`) | `469 / 469` | `12 / 12` | `BYTE-EXACT` | `0.025s` | `0.709s` | **`28.92x`** |
| `MultiPaxos_SMR` (`SYMMETRY`, M2 Max `-workers 8`) | `736,012 / 343,796` | `0 / 0` | `BYTE-EXACT` | `3.422s` | `5.270s` | **`1.54x`** (`23x` less RAM) |
| `MCFlashWithMutexLive` (`12` temporal branches, M2 Max) | `30,196 / 8,096` | `0 / 0` | `BYTE-EXACT` | `0.470s` | `6.020s` | **`12.81x`** (`9.8x` less RAM) |
| `MCFlashWithMutexLive` (`12` branches, Raspberry Pi 4) | `30,196 / 8,096` | `0 / 0` | `BYTE-EXACT` | `6.920s` | `49.798s` | **`7.20x`** (`10.8x` less CPU) |

---

## 4. Reproduce the Oracle Verification Locally

1. Fetch the pinned `tla2tools.jar v1.7.4` oracle and external specification corpora.
2. Build the optimized `tlc-rs` release binary with `cargo build --release`.
3. Run `./examples/verify-oracle.sh` to validate all `18` showcase and SAP tax profiles byte-for-byte.
4. Run `xtask` rulers (`eval-check`, `check-check`, `cli-check`, `liveness-check`, and `bench-check`) before release promotion.

```sh
cargo build --release
./target/release/xtask fetch-oracle
./target/release/xtask doctor
./examples/verify-oracle.sh
./target/release/xtask liveness-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs --work /tmp/tlcrs-live
./target/release/xtask check-check
./target/release/xtask cli-check --binary target/release/tlc-rs --work /tmp/tlcrs-cli
```
