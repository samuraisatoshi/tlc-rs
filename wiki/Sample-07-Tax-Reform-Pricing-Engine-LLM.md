# Sample 07 — Business Rules State Machine (`Sample-07-Tax-Reform-Pricing-Engine-LLM`)

> **Human Edition**: [`Sample-07-Tax-Reform-Pricing-Engine`](./Sample-07-Tax-Reform-Pricing-Engine) · **Router**: [`07-Guided-Samples-For-Developers-LLM`](./07-Guided-Samples-For-Developers-LLM)

## 1. `5W2H` Context Header

```text
WHO=llm-agent
WHAT=SAMPLE_07_COMBINATORIAL_BUSINESS_RULES_DECOMPOSITION
WHEN=modeling-financial-workflows-or-advanced-cfg-directives
WHERE=examples/07-sap-pricing-br-2027/SapPricingBr2027.tla
WHY=demonstrate-1440-initial-combinations-37-vars-symmetry-view-and-liveness
HOW=tlc-rs --tlcrs-llm -config SapPricingBr2027.cfg SapPricingBr2027.tla
HOW_MUCH=compliant_exit=0,buggy_exit=12,generated=15840,distinct=10800
```

## 2. Profile Matrix

| `.cfg` Profile | Key Directive Demonstrated | Expected Exit | Distinct States |
| :--- | :--- | :---: | :---: |
| `SapPricingBr2027.cfg` | `CONSTANT <-`, `CONSTRAINT`, `ACTION_CONSTRAINT`, `12` `INVARIANT`s | `0` | `10,800` |
| `SapPricingBr2027_Liveness.cfg` | `SPECIFICATION`, `5` `WF_vars`, `PROPERTY` | `0` | `10,800` |
| `SapPricingBr2027_Symmetry.cfg` | `SYMMETRY WorkerSymmetry` (`{w1, w2}`) | `0` | `10,800` |
| `SapPricingBr2027_View.cfg` | `VIEW FiscalAuditView` projection | `0` | `5,400` |
| `SapPricingBr2027_Buggy.cfg` | `LegacyStBaseBug = TRUE` | `12` | `361` |
| `SapPricingBr2027_BuggyCredit.cfg` | `PrematureCreditBug = TRUE` | `12` | `1,085` |
| `SapPricingBr2027_BuggyFciSimples.cfg` | `IgnoreFciAndSimplesCapBug = TRUE` | `12` | `469` |
| `SapPricingBr27UfStCnae.cfg` | `27 x 27` UFs, `3` CNAEs, `ICMS-ST`, `14` `INVARIANT`s, `PROPERTY` | `0` | `6,186,240` |
| `SapPricingBr27UfStCnae_Smoke.cfg` | `15`-route multi-region smoke matrix (`dead_count=0`) | `0` | `63,504` |

## 3. Agent Rules

1. Use integer basis points (`bps`) instead of floating-point numbers when modeling financial or statutory formulas in TLA+.
2. Pair every compliant `.cfg` profile with targeted buggy `.cfg` profiles (`exit=12`) to prove invariants have teeth.
