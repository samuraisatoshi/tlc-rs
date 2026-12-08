# Chapter 6 — Java TLC 2.19 Reference Parity and TLA+ Model-Checking Benchmarks

> **LLM Edition**: Read [`06-Java-TLC-Parity-And-Model-Checking-Benchmarks-LLM`](./06-Java-TLC-Parity-And-Model-Checking-Benchmarks-LLM) for deterministic Java TLC parity gates, `.cfg` coverage, and TLA+ benchmark metrics.

Formal verification engines carry strict correctness obligations because engineering decisions rely on their proofs.  
`tlc-rs` validates every subsystem against the pinned upstream Java TLC 2.19 reference binary (`tla2tools.jar v1.7.4`, commit `5a47802b`).  
Every benchmark in this chapter compares TLA+ model-checking speed and RAM usage between `tlc-rs` (Rust) and `tla2tools.jar` (Java) on identical `.tla` specifications.

> [!NOTE]
> These benchmarks measure TLA+ formal model checkers (`tlc-rs` vs Java `tla2tools.jar`). They do not benchmark database products or ERP servers.

---

## 1. Multi-Tier Differential Parity Against Java TLC 2.19 (`tla2tools.jar v1.7.4`)

`tlc-rs` compares normalized stdout, exit codes, state counts, fingerprints, and counterexample traces directly against the upstream Java TLC 2.19 reference:

| Verification Ruler | Target Subsystem | TLA+ Corpus Scope | Java TLC 2.19 Parity Result |
| :--- | :--- | :--- | :--- |
| `lexer-check` / `parser-check` | `tla-syntax` TLA+ lexer & parser | `382` `.tla` modules (`tlaplus-v1.7.4`) | `100%` match (`0` diffs) |
| `config-check` | `tla-syntax` `.cfg` reader | All `.cfg` files across reference corpus | `100%` match (`0` diffs) |
| `sema-check` / `intern-check` | `tla-sema` SANY graph & intern table | Full SANY semantic reference corpus | `100%` match (`0` diffs) |
| `eval-check` | `tla-eval` expression & `ENABLED` engine | `297` spec/config pairs | `297 / 297` identical |
| `check-check` | `tla-check` BFS & DFID state search | `267` model-checking pairs | `267 / 267` identical |
| `cli-check` | `tlc-rs` process CLI & exit codes | `295` corpus + `87` directed + `10` help | `392 / 392` identical |
| `liveness-check` | `tla-check` temporal tableau & Tarjan SCC | `27` temporal `WF`/`SF` specifications | `27 / 27` identical |
| `pcal-*` (`5` rulers) | `tla-pcal` PlusCal AST, labels, TLA+, CRC | `93` PlusCal algorithms | `100%` match (`0` regressions) |
| `bench-check` | Community industrial TLA+ specifications | `tlaplus-examples` (`Paxos`, `Raft`, `Flash`, `EWD998`) | `139 / 139` comparable match |
| `examples/verify-oracle.sh` | End-to-end TLA+ showcase specifications | `22` TLA+ scenarios (`examples/01..09`) | `22 / 22` `BYTE-EXACT` |

---

## 2. Verified TLA+ `.cfg` Directive Coverage Matrix

Every TLC `v1.7.4` configuration directive runs head-to-head against Java TLC 2.19 (`tla2tools.jar`):

| `.cfg` Directive | Verified TLA+ Model-Checking Capability | TLA+ Specification / Corpus |
| :--- | :--- | :--- |
| `INIT` / `NEXT` | Explicit state-machine transition relation | `SapPricingBr2027.cfg`, `check-check` |
| `SPECIFICATION` | Temporal formula with `[][Next]_vars` and `WF`/`SF` fairness | `SapPricingBr2027_Liveness.cfg`, `MCFlashWithMutexLive.cfg` |
| `CONSTANT Name = Value` | Integers, strings, booleans, nested sets, and model values `{w1, w2}` | `SapPricingBr2027_Symmetry.cfg`, `MultiPaxos_SMR.cfg` |
| `CONSTANT Op <- Replacement` | Operator replacement and `[Module]` scoped overrides | `SapPricingBr2027.cfg` (`RoundOp <- HalfUpRoundBps`) |
| `SYMMETRY` | Canonical orbit reduction across `Permutations(S)` | `SapPricingBr2027_Symmetry.cfg`, `MultiPaxos_SMR.cfg` |
| `VIEW` | State projection Tuple fingerprinting (`FiscalAuditView`) | `SapPricingBr2027_View.cfg` (`10,800 -> 5,400` states) |
| `CONSTRAINT` | Reachable state-space pruning predicate (`FiscalLedgerBound`) | `SapPricingBr2027.cfg`, `SapPricingBr2027_Symmetry.cfg` |
| `ACTION_CONSTRAINT` | Step-level transition filter (`MonotonicLifecycleTransition`) | `SapPricingBr2027.cfg` |
| `INVARIANT` | Multi-invariant state safety verification (`12` formal invariants) | All `7` `SapPricingBr2027*.cfg` profiles |
| `PROPERTY` | LTL tableau product + Tarjan SCC counterexample lasso | `SapPricingBr2027_Liveness.cfg`, `UnfairChannel.cfg` |
| `CHECK_DEADLOCK` | Explicit deadlock enablement (`TRUE` / `FALSE`) | `DiningPhilosophers.cfg`, `SapPricingBr2027.cfg` |

---

## 3. TLA+ Model-Checking Benchmarks (`tlc-rs` vs Java TLC `tla2tools.jar`)

### 3.1 Case Study Specification: `SapPricingBr2027.tla` (TLA+ Arithmetic & Liveness Workload)

`examples/07-sap-pricing-br-2027/SapPricingBr2027.tla` is a TLA+ specification that models Brazilian statutory tax-calculation state transitions (`LC 214/2025` and `EC 132/2023`).  
We use this `.tla` specification as a TLA+ model-checking workload to stress-test integer arithmetic, `37` state variables, `SYMMETRY`, `VIEW`, and `WF_vars` liveness.

| # | Formal Rule Domain in `SapPricingBr2027.tla` | Statutory Reference Modeled | TLA+ Invariant Verified by `tlc-rs` and `tla2tools.jar` |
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

### 3.2 TLA+ Model-Checking Speed & Memory Benchmark (`tlc-rs` vs Java TLC 2.19)

All rows below measure `tlc-rs` against Java TLC 2.19 (`tla2tools.jar v1.7.4`) checking the exact same TLA+ `.tla` and `.cfg` files:

| TLA+ Specification & `.cfg` Workload | States (`gen` / `dist`) | Exit (`rs` / `jar`) | Java TLC Parity | `tlc-rs` (Rust) | `tla2tools.jar` (Java TLC 2.19) | `tlc-rs` Speedup vs Java TLC |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| `SapPricingBr2027.cfg` (`12` invariants + constraints) | `15,840 / 10,800` | `0 / 0` | `BYTE-EXACT` | `0.200s` | `1.113s` | **`5.57x` faster** |
| `SapPricingBr2027_Liveness.cfg` (`5` `WF_vars` + `PROPERTY`) | `15,840 / 10,800` | `0 / 0` | `BYTE-EXACT` | `0.385s` | `8.936s` | **`23.20x` faster** |
| `SapPricingBr2027_Symmetry.cfg` (`SYMMETRY` `{w1, w2}`) | `16,560 / 10,800` | `0 / 0` | `BYTE-EXACT` | `0.196s` | `0.963s` | **`4.91x` faster** |
| `SapPricingBr2027_View.cfg` (`VIEW` projection) | `8,280 / 5,400` | `0 / 0` | `BYTE-EXACT` | `0.091s` | `0.812s` | **`8.97x` faster** |
| `SapPricingBr2027_Buggy.cfg` (`vBC` cascade counterexample) | `361 / 361` | `12 / 12` | `BYTE-EXACT` | `0.012s` | `0.672s` | **`56.47x` faster** |
| `SapPricingBr2027_BuggyCredit.cfg` (Art. 47 counterexample) | `1,085 / 1,085` | `12 / 12` | `BYTE-EXACT` | `0.040s` | `0.743s` | **`18.44x` faster** |
| `SapPricingBr2027_BuggyFciSimples.cfg` (`FCI` counterexample) | `469 / 469` | `12 / 12` | `BYTE-EXACT` | `0.025s` | `0.709s` | **`28.92x` faster** |
| `SapPricingBr27UfStCnae.cfg` (`27x27` UFs, `3` CNAEs, `ICMS-ST`, `14` inv, `-workers 4`) | `8,964,432 / 6,186,240` | `0 / 0` | `BYTE-EXACT` | `22.00s` (`848 MiB` RAM) | `48.79s` (`3,721 MiB` RAM) | **`2.22x` faster** (`4.4x` less RAM) |
| `WideFrontierProf` (`10` invariants + `2` action props + `SYMMETRY`, `-workers 4`) | `62,180,033 / 8,476,800` | `0 / 0` | `BYTE-EXACT` | `30.22s` (`503 MiB` RAM; `305 MiB` spill) | `90.97s` (`3,234 MiB` RAM) | **`3.01x` faster** (`6.4x`–`10.6x` less RAM) |
| `K2_MultiQuant3Vars_7` (`3`-var `\A` + `2`-level `Fcn` `EXCEPT`, `-workers 4`) | `4,751,276 / 726,206` | `0 / 0` | `BYTE-EXACT` | `3.94s` (`264 MiB` RAM) | `14.36s` (`2,949 MiB` RAM) | **`3.64x` faster** (`11.2x` less RAM) |
| `K4_LetAndParamOps_Fixed` (`LET` + `3`-param ops + action prop, `-workers 4`) | `14,799,937 / 1,946,784` | `0 / 0` | `BYTE-EXACT` | `4.22s` (`273 MiB` RAM) | `11.87s` (`3,095 MiB` RAM) | **`2.81x` faster** (`11.3x` less RAM) |
| `MultiPaxos_SMR` (`SYMMETRY`, M2 Max `-workers 8`) | `736,012 / 343,796` | `0 / 0` | `BYTE-EXACT` | `3.422s` | `5.270s` | **`1.54x` faster** (`23x` less RAM) |
| `MCFlashWithMutexLive` (`12` temporal branches, M2 Max) | `30,196 / 8,096` | `0 / 0` | `BYTE-EXACT` | `0.470s` | `6.020s` | **`12.81x` faster** (`9.8x` less RAM) |
| `MCFlashWithMutexLive` (`12` branches, Raspberry Pi 4) | `30,196 / 8,096` | `0 / 0` | `BYTE-EXACT` | `6.920s` | `49.798s` | **`7.20x` faster** (`10.8x` less CPU) |

---

## 4. Reproduce the Java TLC 2.19 Differential Verification Locally

1. Download the pinned upstream Java TLC 2.19 reference (`tla2tools.jar v1.7.4`) and external TLA+ corpora.
2. Build the optimized `tlc-rs` release binary with `cargo build --release`.
3. Run `./examples/verify-oracle.sh` to compare `tlc-rs` against `tla2tools.jar` across all `22` showcase TLA+ profiles.
4. Run `xtask` parity rulers (`eval-check`, `check-check`, `cli-check`, `liveness-check`, and `bench-check`) before release promotion.

```sh
cargo build --release
./target/release/xtask fetch-oracle
./target/release/xtask doctor
./examples/verify-oracle.sh
./target/release/xtask liveness-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs --work /tmp/tlcrs-live
./target/release/xtask check-check
./target/release/xtask cli-check --binary target/release/tlc-rs --work /tmp/tlcrs-cli
```
