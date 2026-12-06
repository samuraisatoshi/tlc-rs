# Example 07 — SAP S/4HANA Pricing Validation for Brazil 2027 Tax Reform

## 1. Engineering Problem

In `2027`, Brazil's Tax Reform (`EC 132/2023` and `LC 214/2025`) extinguishes `PIS`/`COFINS`, activates federal `CBS` (`~8.8%`) and test `IBS` (`0.1%`) calculated **outside the price (*por fora*)**, keeps `ICMS` active, adds `Imposto Seletivo` (`IS`) into the `CBS`/`IBS` base, and introduces **Split Payment** settlement.

When SAP teams adapt `RVABRA`/`TAXBRA` condition tables (`V/08`), pointing the `BASB` base step to a legacy subtotal that still includes `ICMS` silently overcharges `CBS` and `IBS` on taxed items while passing basic zero-ICMS unit tests.

## 2. `.cfg` Configuration Rationale

### Why Discrete Representative Domains Avoid State Explosion
Instead of testing `1..1000000` centavos, `SapPricingBr2027.tla` picks one representative value per equivalence class (`2 * 2 * 3 * 3 = 36` initial combinations, `144` total states across `4` billing stages):

- **`BasePrices = {10000, 20000}`** (R\$ 100,00 and R\$ 200,00 in centavos): Scaling to centavos keeps `0.1%` (`1` permille) and `8.8%` (`88` permille) in exact integer arithmetic without floating-point drift.
- **`Discounts = {0, 1000}`**: Tests both no-discount and unconditional-discount (`RA01`) exclusion from `vBC` (`LC 214/2025` Art. 12).
- **`ItemClasses = {"STANDARD", "SELETIVO", "ISENTO_CBS_IBS"}`**: Covers regular items, excise-taxed items (`JSEL` enters `vBC`), and tax-exempt items (`vbc = 0`).
- **`IcmsRates = {0, 12, 18}`**: `0%` passes even buggy schemas, whereas `12%` and `18%` immediately expose `ICMS` cascading into `vBC`!
- **`Completed` action + `-coverage 1`**: Verifies every billing stage (`draft -> priced -> billed -> settled_split`) fires `36` times with `0` dead actions.

### Two `.cfg` Files Comparing Before and After Fix
1. **`SapPricingBr2027_Buggy.cfg` (`LegacyBaseBug = TRUE`)**: Simulates `BASB` reading `net + IS + ICMS`. Fails `PorForaNonCascadingBase` in `2` steps (`exit=12`, `report-buggy.tsv`, `report-buggy.html`).
2. **`SapPricingBr2027.cfg` (`LegacyBaseBug = FALSE`)**: Uses `BASB = net + IS` (*por fora*). Proves all `5` statutory invariants across all `144` states in `5.5 ms` (`exit=0`, `proof=yes`, `report.tsv`, `report.html`).
