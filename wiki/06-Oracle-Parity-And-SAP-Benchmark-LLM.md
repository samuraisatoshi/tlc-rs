# Chapter 6 — Oracle Parity and SAP Tax Benchmark (`06-Oracle-Parity-And-SAP-Benchmark-LLM`)

> **Human Edition**: [`06-Oracle-Parity-And-SAP-Benchmark`](./06-Oracle-Parity-And-SAP-Benchmark)

## 1. `5W2H` Context Header

```text
WHO=llm-agent
WHAT=ORACLE_PARITY_AND_STATUTORY_SAP_BENCHMARK
WHEN=auditing-parity-or-authoring-complex-cfg-models
WHERE=examples/07-sap-pricing-br-2027,xtask,golden
WHY=guarantee-100pct-tla2tools-v1.7.4-equivalence-under-extreme-rules
HOW=run-verify-oracle-and-13-differential-xtask-rulers
HOW_MUCH=sap_states=10800,sap_vars=37,sap_invariants=12,sap_cfgs=7,diffs=0
```

## 2. Differential Oracle Rulers (`tla2tools.jar v1.7.4` SHA-256 `936a2620...`)

| Ruler Command | Scope | Pass Criterion |
| :--- | :--- | :--- |
| `xtask lexer-check` / `parser-check` / `config-check` | `382` `.tla` + `.cfg` manifests | `0` diffs |
| `xtask sema-check` / `intern-check` / `value-check` | SANY semantic graph + intern + values | `0` diffs |
| `xtask eval-check` | `297` evaluator & `ENABLED` pairs | `297/297` identical |
| `xtask check-check` | `267` BFS/DFID search summaries | `267/267` identical |
| `xtask cli-check --binary target/release/tlc-rs` | `295` corpus + `87` directed + `10` help | `392/392` identical |
| `xtask liveness-check --jar .refs/tla2tools.jar` | `27` temporal `WF`/`SF` tableau specs | `27/27` identical |
| `xtask pcal-port` / `pcal-labels` / `pcal-ast-raw` / `pcal-gen` / `pcal-crc` | `93` PlusCal specs | `0` regressions |
| `xtask bench-check --jar .refs/tla2tools.jar --classes same` | `139` `tlaplus-examples` industrial specs | `139/139` identical |
| `./examples/verify-oracle.sh` | `18` showcase + `7` `SapPricingBr2027` profiles | `18/18` `BYTE-EXACT` |

## 3. Verified `.cfg` Directives (`ModelConfig v1.7.4`)

| Directive | Syntax Pattern | Verified By |
| :--- | :--- | :--- |
| Transition & Temporal | `INIT`, `NEXT`, `SPECIFICATION` | `SapPricingBr2027.cfg`, `SapPricingBr2027_Liveness.cfg` |
| Constants & Model Values | `CONSTANT K = {2026, 2027}`, `SapWorkers = {w1, w2}` | `SapPricingBr2027_Symmetry.cfg` |
| Operator Overrides | `CONSTANT RoundOp <- HalfUpRoundBps` | `SapPricingBr2027.cfg` |
| State Reduction | `SYMMETRY WorkerSymmetry`, `VIEW FiscalAuditView` | `SapPricingBr2027_Symmetry.cfg`, `SapPricingBr2027_View.cfg` |
| Search Pruning | `CONSTRAINT FiscalLedgerBound`, `ACTION_CONSTRAINT MonotonicLifecycleTransition` | `SapPricingBr2027.cfg` |
| Safety & Liveness | `INVARIANT` (`12` rules), `PROPERTY` (`WF_vars`), `CHECK_DEADLOCK TRUE` | `SapPricingBr2027_Liveness.cfg` |

## 4. `SapPricingBr2027.tla` Statutory Invariant Map (Brazil Tax Laws in Force)

| Invariant Name | Legal Basis | Violation Trigger Profile |
| :--- | :--- | :--- |
| `Transition2026And2027RegimeCompliance` | `LC 214/2025` Arts. 343, 344, 348; `EC 132/2023` Art. 126; `STF Tema 69` | Dual `2026` `PIS/COFINS` uncompensated burden or `2027` residual `PIS/COFINS`/`IPI` |
| `LegacyTaxesAndStExcludedFromVbc` | `LC 214/2025` Art. 12 §§1–2 | `SapPricingBr2027_Buggy.cfg` (`LegacyStBaseBug = TRUE`, `exit=12`) |
| `ExportAndZfmConstitutionalImmunity` | `CF/88` Arts. 153/155/156-A; `EC 132/2023` Art. 92-B; `LC 214/2025` Arts. 79, 439 | Non-zero tax on `EXTERIOR_EXPORT` or `MANAUS_AM_ZFM` goods |
| `SenateResolutionsAndMvaAjustadaCompliance` | `Res. Senado 22/1989` & `13/2012`; `Convênio ICMS 142/2018` Cl. 11ª | `SapPricingBr2027_BuggyFciSimples.cfg` (`IgnoreFciAndSimplesCapBug = TRUE`, `exit=12`) |
| `DifalAndFcpDestinationExclusivity` | `EC 87/2015`; `LC 190/2022`; `EC 31/2000` | `DIFAL` colliding with `ICMS-ST` or `FCP` charged outside `PE` |
| `DifferentiatedRegimesAndCestaBasicaZero` | `EC 132/2023` Arts. 8–9; `LC 214/2025` Art. 127 & Anexo I | Non-zero `IVA` on `Cesta Básica` or wrong `60%`/`30%` reduction factor |
| `SimplesNacionalCreditTransferCap` | `LC 123/2006`; `LC 214/2025` Arts. 41 & 47 | Over-crediting `SIMPLES_DAS_INSIDE` (`> 35%` factor) or crediting `B2C` |
| `CreditConditionedOnEffectiveTaxPayment` | `LC 214/2025` Arts. 27 & 47 | `SapPricingBr2027_BuggyCredit.cfg` (`PrematureCreditBug = TRUE`, `exit=12`) |
| `FederativeDestinationPrinciple` | `EC 132/2023` Art. 156-A §1º VII | Non-zero `originCityIbs` retained at origin municipality |
| `SplitPaymentAndWithholdingConservation` | `LC 214/2025` Arts. 31–35; `LC 227/2026` (`CGIBS`); `LC 116/2003` Art. 6º | Penny leak across supplier cash, `CBS`/`CGIBS` splits, `excessSplitHeld`, or `ISS-ST` |
| `CancelledDocumentZeroLiability` | `LC 214/2025` & `LC 227/2026` NF-e cancellation rules | Residual tax, cash, or credit after `CancelElectronicInvoice` |
| `EveryIssuedDocumentEventuallyExtinguishesAndReconciles` | `PROPERTY` (`WF_vars` liveness + `LC 227/2026` `CGIBS` refund closure) | Stuck `settled_overheld` escrow or unextinguished `pending_manual_darf` |

## 5. Mandatory Agent Verification Rules

1. Run `tlc-rs --tlcrs-sany --tlcrs-llm -config <Cfg> <Spec.tla>` after every `.tla` or `.cfg` edit.
2. Include `-coverage 1` on safety runs and verify `dead_count=0` before claiming exhaustive coverage.
3. Run `./examples/verify-oracle.sh` whenever modifying `examples/` or core evaluator/checker crates.
4. Do not claim oracle equivalence unless exit code, state totals, and normalized stdout match `tla2tools.jar`.
