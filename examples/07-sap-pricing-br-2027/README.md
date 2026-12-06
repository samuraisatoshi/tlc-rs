# SAP S/4HANA Pricing Validation — Brazil 2027 Tax Reform (`LC 214/2025`)

`SapPricingBr2027.tla` verifies an SAP Pricing Procedure (`V/08` condition steps) for the `2027` Brazilian consumption tax rules.

## 1. Modeled SAP Condition Steps and `2027` Statutory Rules

| SAP Condition | Variable | `2027` Rule (`EC 132/2023` & `LC 214/2025`) |
|---|---|---|
| `PR00` | `pr00` | Catalog item price in centavos (`10000` or `20000`) |
| `RA01` | `discount` | Unconditional discount (`0` or `1000`), excluded from `vBC` |
| `JIC1` | `jicms` | State `ICMS` (`0%`, `12%`, `18%`), remains active in `2027` |
| `JSEL` | `jsel` | Federal `Imposto Seletivo` (`10%` on `SELETIVO` items), enters `vBC` |
| `JPIS` / `JCOF` | `jpis`, `jcof` | Extinguished in `2027` (`0` centavos) |
| `BASB` | `vbc` | `CBS`/`IBS` base *por fora*: `(pr00 - discount) + jsel` (excludes `ICMS`, `CBS`, `IBS`) |
| `JCBS` | `jcbs` | Federal `CBS` (`8.8%` = `88` permille on `vbc`) |
| `JIBS` | `jibs` | State and municipal `IBS` `2027` test rate (`0.1%` = `1` permille on `vbc`) |
| `NF_TOTAL` | `nfTotal` | Invoice total `(pr00 - discount) + jsel + jcbs + jibs` |
| `SPLIT` | `treasurySplit`, `supplierReceived`, `buyerCredit` | Financial Split Payment conserving `nfTotal` and gating buyer tax credit |

## 2. Two Configurations and Their Verdicts

1. **`SapPricingBr2027.cfg` (`LegacyBaseBug = FALSE`) — Compliant Schema**:
   - Passes all `5` invariants across all `144` reachable states (`exit=0`, `VALID_EXHAUSTIVE`, `proof=yes`, `0` dead actions).
   - Output files: `report.tsv`, `report.html`, and `stdout.txt`.
2. **`SapPricingBr2027_Buggy.cfg` (`LegacyBaseBug = TRUE`) — `From-To` Base Contamination Defect**:
   - Models a common `RVABRA`/`TAXBRA` migration mistake where `BASB` includes `JIC1` (`ICMS`) inside `vbc`.
   - Fails `PorForaNonCascadingBase` in `2` steps (`exit=12`, `INVARIANT_VIOLATED`, `proof=no`).
   - Output files: `report-buggy.tsv`, `report-buggy.html`, and `stdout-buggy.txt`.
