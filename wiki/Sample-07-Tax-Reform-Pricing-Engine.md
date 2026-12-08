# Sample 07 — Business Rules State Machine (`SapPricingBr2027.tla`)

> **LLM Edition**: Read [`Sample-07-Tax-Reform-Pricing-Engine-LLM`](./Sample-07-Tax-Reform-Pricing-Engine-LLM) · **Back to Index**: [`07-Guided-Samples-For-Developers`](./07-Guided-Samples-For-Developers)

## 1. Why Backend Developers Should Read This Sample

Many developers think TLA+ is only for distributed consensus algorithms like Paxos or Raft.  
In reality, **complex financial and tax workflows** suffer from just as many combinatorial edge-case bugs as distributed databases!  
`SapPricingBr2027.tla` models an invoicing and split-payment lifecycle (`draft -> priced -> billed -> settled / cancelled / refunded`) across `1,440` initial order combinations.  
Those combinations span `2026` and `2027` tax rules, interstate rates, imported content, discounts, credit memos, and `Simples Nacional`.

> [!NOTE]
> This sample is a pure TLA+ specification (`SapPricingBr2027.tla`) verified by `tlc-rs`. It requires zero SAP software or external databases.

---

## 2. Decomposition of the Architecture (`examples/07-sap-pricing-br-2027/SapPricingBr2027.tla`)

| Building Block in `SapPricingBr2027.tla` | Everyday Backend Code Equivalent |
| :--- | :--- |
| `37` `VARIABLES` (`docStage`, `vBC`, `cbs`, `ibs`, `buyerIvaCredit`, ...) | Columns of an `invoices` and `tax_ledger` database record. |
| `Init` (`1,440` combinations via `\in`) | Parameterized property-based test generator trying every combination of year, origin/destination state, buyer type, and tax regime at once. |
| `PriceOrder` / `IssueElectronicInvoice` | Pricing service calculating basis-point (`bps`) integer taxes and emitting an electronic invoice (`NF-e` / `NFS-e`). |
| `SettleStandardSplit` / `SettleSimplifiedOverhold` / `ReconcileCgibsRefund` | Payment gateway splitting tax directly to government accounts and refunding overheld amounts. |
| `ApplyFiftyPercentCreditMemo` / `CancelElectronicInvoice` | Post-billing `50%` partial return or `100%` invoice cancellation zeroing all tax liabilities. |
| `Buggy` `.cfg` flags (`LegacyStBaseBug = TRUE`, `PrematureCreditBug = TRUE`) | Feature flags that inject real-world accounting bugs so you can watch `tlc-rs` catch them in `< 50 ms` (`exit=12`). |

---

## 3. Seven `.cfg` Profiles Showing Advanced `tlc-rs` Features

| `.cfg` File | Feature Taught to Developers | Result |
| :--- | :--- | :--- |
| `SapPricingBr2027.cfg` | `CONSTANT RoundOp <- HalfUpRoundBps` swaps a math helper function from `.cfg` without editing `.tla`. | `exit=0` (`10,800` states) |
| `SapPricingBr2027_Liveness.cfg` | `PROPERTY` proves every issued invoice eventually reaches a reconciled terminal state (no stuck money). | `exit=0` (`0.38s`) |
| `SapPricingBr2027_Symmetry.cfg` | `SYMMETRY WorkerSymmetry` collapses identical worker permutations `{w1, w2}`. | `exit=0` (`10,800` states) |
| `SapPricingBr2027_View.cfg` | `VIEW FiscalAuditView` deduplicates states by a selected subset of columns (`10,800 -> 5,400` states). | `exit=0` (`5,400` states) |
| `SapPricingBr2027_Buggy*.cfg` (`3` files) | Injects tax-base cascade, unpaid credit unlock, and imported-rate bugs. | `exit=12` (counterexample trace) |
| `SapPricingBr27UfStCnae.cfg` | Scales rules to all `27 x 27` Brazilian states, `3` CNAE groups, and `ICMS-ST` (`22.0s` vs `48.8s` in Java). | `exit=0` (`6,186,240` states) |

---

## 4. Run the Compliant and Buggy Profiles

1. Verify all `10,800` compliant states in `0.2s`.
2. Run `SapPricingBr2027_BuggyCredit.cfg` to watch `tlc-rs` catch a buyer claiming tax credit before paying the tax (`exit=12`).

```sh
tlc-rs --tlcrs-llm -config examples/07-sap-pricing-br-2027/SapPricingBr2027.cfg examples/07-sap-pricing-br-2027/SapPricingBr2027.tla
tlc-rs --tlcrs-llm -config examples/07-sap-pricing-br-2027/SapPricingBr2027_BuggyCredit.cfg examples/07-sap-pricing-br-2027/SapPricingBr2027.tla
```
