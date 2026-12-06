# Example 07 — The Cross-Border Soda Truck & Tax Substitution Trap (`SapPricingBr2027`)

Languages: **EN-US** | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. The Playful Story: One Factory, Two States, Three Mayors, and Two Hidden Markups!

Imagine a craft beverage & field-service company headquartered in **São Paulo Capital (`SP`)** on **January 2, 2027**.
Every morning, two wholesale orders of **`BRL 1,000.00`** (`pr00 = 100000` centavos) leave the gate:
- **Truck 1 (`SP_CAP_TO_CAMPINAS_SP`)**: drives `90 km` inland to **Campinas (`SP`)** — **same state (`SP`), different municipality (`Campinas`)**!
- **Truck 2 (`SP_CAP_TO_BH_MG`)**: crosses the state border to **Belo Horizonte (`MG`)** — **different state (`MG`) AND different municipality (`Belo Horizonte`)**!

Under **Constitutional Amendment `EC 132/2023`**, **Complementary Law `LC 214/2025`**, and **`Convênio ICMS 142/2018`**, old taxes and new taxes ride in the **same invoice** in `2027`:

1. **`PIS` & `COFINS` Extinguished (`= 0`) -> `2027` `IVA Dual` (`8.80%` Combined Cap, `LC 214/2025` Arts. 343–344)**:
   - **`8.70%` Federal `CBS` (`870 bps`)** goes to the Federal Union (`0.10%` deducted during `2027–2028` to offset the `IBS` test rate!).
   - **`0.05%` State `IBS` + `0.05%` Municipal `IBS` (`10 bps` total)** go **`100%` to the Buyer's State (`SP` or `MG`) and Buyer's City Hall (`Campinas` or `Belo Horizonte`)** — São Paulo Capital gets `BRL 0.00` of `IBS`!
2. **Stripping Legacy *Por Dentro* Taxes Out of `vBC` (`LC 214/2025` Art. 12 §2º V & Art. 417 §4º)**:
   - Brazilian catalog prices (`PR00`) embed legacy `ICMS` (`18%` intrastate / `12%` interstate) or `ISS` (`5%`) *inside* the price (*por dentro*).
   - By law, **highlighted `ICMS` (`jicmsOwn`), `ISS` (`jissRet`), AND `ICMS-ST` (`jicmsSt`) MUST be excluded from the `CBS`/`IBS` base (`vBC = grossPrice + jsel - jicmsOwn - jissRet`)**!
3. **Interstate *Substituição Tributária* Requires `MVA Ajustada` (`Convênio ICMS 142/2018` Cláusula 11ª §1º)**:
   - Inside `SP` (`SP -> Campinas`, `18% -> 18%`), the presumed retail margin is **`MVA = 40%`**.
   - Crossing `SP -> MG` (`12%` interstate -> `18%` internal in `MG`), the factory must apply **`MVA Ajustada = ((1.40 * 0.88) / 0.82) - 1 = 50.24%`** (`BRL 150.43` of `ICMS-ST` vs `BRL 132.00` unadjusted!).
4. **Bank Split Payment vs Buyer Municipal `ISS-ST` Withholding (`LC 214/2025` Arts. 31–35 vs `LC 116/2003` Art. 6º)**:
   - The bank splits `CBS + IBS-State + IBS-City` at settlement (unlocking `buyerIvaCredit`), while Municipal `ISS-ST` (`5%`) is withheld separately by the buyer for their local City Hall!

---

## 2. The Friday-Night SAP `V/08` + `J1BTAX` Bug (`LegacyStBaseBug = TRUE`)

In `SapPricingBr2027_Buggy.cfg`, the consultant maps `BASB` (`vBC`) to `grossPrice + calcIs + calcIcmsSt` — forgetting to deduct *por dentro* `ICMS`/`ISS` (`Art. 12 §2º V`) AND letting `ICMS-ST` (`BX41`) cascade into `CBS`/`IBS`!

```mermaid
flowchart TD
    ORDER["Gross Line: BRL 1,000.00 from SP Capital<br/>to Campinas/SP or Belo Horizonte/MG"] --> J1B["SAP V/08 + J1BTAX Engine<br/>1. Deduct por-dentro ICMS (18%/12%) or ISS (5%)<br/>2. Apply Intra MVA (40%) vs Interstate MVA Ajustada (50.24%)<br/>3. vBC = Gross + Excise - ICMS_Own - ISS (NO ICMS-ST!)"]
    J1B --> SPLIT["Settlement (settled_split)"]
    SPLIT --> SUP["Supplier Net Cash"]
    SPLIT --> IVA["Bank Split Payment: CBS (8.70%) + Dest State/City IBS (0.10%)"]
    SPLIT --> MUN["Buyer Withholding: Dest City ISS-ST (5%)"]
```

---

## 3. Equivalence-Partitioned `.cfg` & Measured Oracle Results (`128` States)

`2` routes × `4` regimes (`REGULAR_NO_ST`, `STATE_ICMS_ST_MVA`, `MUNICIPAL_ISS_ST_RET`, `EXCISE_AND_ICMS_ST`) × `2` prices × `2` discounts = **`32` initial invoices** × **`4` stages** = **`128` distinct states**:

- **[`SapPricingBr2027_Buggy.cfg`](SapPricingBr2027_Buggy.cfg) (`LegacyStBaseBug = TRUE`)**: Fails `LegacyTaxesAndStExcludedFromVbc` in **`2` steps (`exit=12`)** — see [`explain-buggy.txt`](explain-buggy.txt) and [`report-buggy.html`](report-buggy.html)!
- **[`SapPricingBr2027.cfg`](SapPricingBr2027.cfg) (`LegacyStBaseBug = FALSE`)**: Exhaustively proves **`TypeOK` + `7` statutory invariants** across all `160` transitions and `128` states (`exit=0`, `proof=yes`, `dead_count=0`), `BYTE-EXACT` with `tla2tools.jar`!
